use super::{
    Game,
    api_values::{BlockEntitySnapshotError, TryIntoApi, finish_block_entity_writeback},
};

use crate::game::block_entity_tick_items::TickSelf;
use mod_api::__private::game::*;
use horizon_core::nbt::Compound;
use horizon_client::containers::ModBlockEntity as EngineBlockEntity;

/// The tick's own edits (`api`, which started from `start`) laid over what the host wrote to the
/// entity meanwhile (`entity`): a key of the saved compound the part changed or removed takes the
/// part's value, every other key keeps the host's; items and data slots are the part's. The
/// result carries a revision above the entity's, so the checked write-back applies it.
fn merge_host_writes(
    entity: &EngineBlockEntity,
    api: mod_api::ModBlockEntity,
    start: &Compound,
) -> mod_api::ModBlockEntity {
    let mut fields = (*api).clone();
    let mut merged = entity.nbt.clone();
    for (key, value) in &fields.nbt {
        if start.get(key) != Some(value) {
            merged.insert(key.clone(), value.clone());
        }
    }
    for key in start.keys().filter(|key| !fields.nbt.contains_key(*key)) {
        merged.remove(key);
    }
    fields.nbt = merged;
    let changes = entity.revision().changes().max(api.revision().changes()) + 1;
    mod_api::ModBlockEntity::from_snapshot(
        api.id().to_owned(),
        fields,
        mod_api::item::containers::ModRevision::from_snapshot(
            entity.revision().identity(),
            changes,
        ),
    )
}

impl Game<'_> {
    /// Whether `entity` is the block entity whose tick is running: a handle for its position
    /// (`block_entity_identity`) in the level in place, while the tick's state is parked.
    fn is_ticking_self(&self, entity: mod_api::BlockEntityRef) -> bool {
        let Some(me) = &self.block_entity_tick_self else {
            return false;
        };
        let fields = entity.fields();
        let pos = fields.position;
        (pos[0], pos[1], pos[2]) == me.pos
            && self.world.block_entities.generation(&me.pos) == Some(fields.generation)
            && self
                .native_level_read_world(fields.level)
                .is_some_and(|world| std::ptr::eq(world, &self.world))
    }

    /// The saved data of the ticking block entity as the tick stands (`BlockEntity.saveWithoutMetadata`):
    /// None when `entity` is another block entity. A host read made during the entity's own tick sees
    /// what the tick began with and the host writes it made since; the part's own edits to the
    /// snapshot it was given are not visible until the tick ends.
    pub(super) fn tick_self_data(
        &self,
        entity: mod_api::BlockEntityRef,
    ) -> Option<horizon_core::nbt::Compound> {
        if !self.is_ticking_self(entity) {
            return None;
        }
        let me = self.block_entity_tick_self.as_ref()?;
        let mut data = me.entity.nbt.clone();
        if me.entity.items.iter().any(Option::is_some) {
            data.insert("Items".into(), horizon_client::save::encode_items(&me.entity.items));
        }
        Some(data)
    }

    /// A host write of saved data (`block_entity_merge_data`, `block_entity_replace_data`) to the
    /// ticking block entity: applied to the tick's state, kept when the tick ends, laid under the
    /// part's own edits of the same keys. Item slots are not written this way (`Items` is
    /// refused: the part holds them in its snapshot). None when `entity` is another block entity.
    pub(super) fn tick_self_write(
        &mut self,
        entity: mod_api::BlockEntityRef,
        data: &horizon_core::nbt::Compound,
        replace: bool,
    ) -> Option<Result<bool, mod_api::BlockEntityError>> {
        if !self.is_ticking_self(entity) {
            return None;
        }
        let mut data = data.clone();
        for field in ["id", "x", "y", "z"] {
            data.remove(&field.into());
        }
        if data.contains_key(&"Items".into())
            || horizon_client::nbt_path::too_deep(&horizon_core::nbt::Tag::Compound(data.clone()), 0)
        {
            return Some(Ok(false));
        }
        let me = self.block_entity_tick_self.as_mut()?;
        let old = horizon_core::nbt::Tag::Compound(me.entity.nbt.clone());
        let base = if replace {
            horizon_core::nbt::Tag::Compound(Default::default())
        } else {
            old.clone()
        };
        let horizon_core::nbt::Tag::Compound(merged) =
            horizon_client::data_cmd::merged(&base, &horizon_core::nbt::Tag::Compound(data))
        else {
            return Some(Ok(false));
        };
        if horizon_core::nbt::Tag::Compound(merged.clone()) == old {
            return Some(Ok(false));
        }
        me.start.get_or_insert_with(|| me.entity.nbt.clone());
        me.entity.nbt = merged;
        let pos = me.pos;
        self.world.modified.insert((pos.0 >> 4, pos.2 >> 4));
        Some(Ok(true))
    }

    pub(in crate::game) fn api_block_entity_tick(
        &mut self,
        pos: [i32; 3],
        entity: &mut horizon_client::containers::ModBlockEntity,
        slots: usize,
    ) -> bool {
        // Normalize the outgoing snapshot, not the original entity: Unchanged
        // must restore even a legacy unnormalized payload byte-for-byte.
        let mut fields = mod_api::item::containers::ModBlockEntityFields {
            nbt: entity.nbt.clone(),
            items: if slots == 0 {
                Vec::new()
            } else {
                let Ok(items) = entity.items.try_into_api() else {
                    if entity.items.len() < slots {
                        entity.items.resize(slots, None);
                    }
                    return true;
                };
                items
            },
            data: entity.data.clone(),
        };
        if fields.items.len() < slots {
            fields.items.resize(slots, None);
        }
        let normalized_items = (slots == 0 && !entity.items.is_empty())
            .then(|| horizon_client::save::encode_items(&entity.items));
        if let Some(items) = &normalized_items {
            fields.nbt.insert("Items".into(), items.clone());
        }
        // The old take path performed these DerefMut writes before snapshotting.
        // Retain its Changed revision exactly, but defer those writes until chosen.
        let normalization_writes =
            u64::from(entity.items.len() < slots) + if normalized_items.is_some() { 2 } else { 0 };
        let mut api = mod_api::ModBlockEntity::from_snapshot(
            entity.id().to_owned(),
            fields,
            mod_api::item::containers::ModRevision::from_snapshot(
                entity.revision().identity(),
                entity.revision().changes() + normalization_writes,
            ),
        );
        let revision = api.revision();
        let mut reply = mod_api::BlockEntityTickReply::Changed;
        // The entity stays reachable for the call: the host's reads of it see the tick's
        // state, and its writes land in it (`block_entity_tick_self`).
        let parent = self.block_entity_tick_self.replace(Box::new(TickSelf {
            pos: (pos[0], pos[1], pos[2]),
            entity: std::mem::take(entity),
            start: None,
        }));
        self.native_block_entity_tick(&mut reply, pos, &mut api);
        let parked = std::mem::replace(&mut self.block_entity_tick_self, parent);
        if let Some(parked) = parked {
            *entity = parked.entity;
            if let Some(start) = parked.start {
                api = merge_host_writes(entity, api, &start);
            }
        }
        let changed = reply == mod_api::BlockEntityTickReply::Changed;
        if changed {
            // Preserve the existing Changed normalization before checked apply.
            if entity.items.len() < slots {
                entity.items.resize(slots, None);
            }
            if let Some(items) = normalized_items {
                entity.items.clear();
                entity.nbt.insert("Items".into(), items);
            }
        }
        if let Some(scope) = &mut self.block_entity_tick_items
            && scope.items.is_some()
        {
            scope.unchanged = !changed;
            if changed {
                scope.snapshot = Some(Box::new((api, revision)));
            }
            return changed;
        }
        if !changed {
            return false;
        }
        let _ = finish_block_entity_writeback(
            entity,
            &api,
            revision,
            self.items(),
            "block_entity_tick",
            if self.block_entity_tick_key.as_ref().is_none_or(|key| {
                !key.unbalanced && key.failure_generation == self.wasm_dispatch_failures.get()
            }) {
                Ok(())
            } else {
                Err(BlockEntitySnapshotError::InvalidRevision)
            },
        );
        true
    }
}
