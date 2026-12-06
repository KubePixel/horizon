use super::*;

/// The extra worn stacks one entity answered this tick (`extra_worn_stacks`).
pub(in crate::game) struct ExtraWorn {
    entity: u32,
    tick: (u64, i64),
    stacks: Vec<ItemStack>,
}

impl Game<'_> {
    /// The stacks the player `entity` wears outside the vanilla equipment slots, as a mod pushes
    /// them in `extra_worn_stacks` (an accessory mod's slots). Every engine check of worn pieces
    /// reads them after the armour slots. With no mod running it is an empty `Vec` with no
    /// allocation; with one, the answer is kept for the tick (the game's tick and level time) and
    /// entity, because piglin AI builds the player's view several times a tick and each
    /// check would otherwise call the mod again.
    pub(crate) fn extra_worn(&self, entity: u32) -> Vec<ItemStack> {
        let Some(epoch) = self.native_lifecycle.epoch() else {
            return Vec::new();
        };
        let tick = (self.ticks, self.world.game_time);
        if let Some(kept) = self.extra_worn.borrow().as_ref()
            && kept.entity == entity
            && kept.tick == tick
        {
            return kept.stacks.clone();
        }
        let mut stacks = Vec::new();
        self.native_extra_worn_stacks(mod_api::EntityRef::new(epoch, entity), &mut stacks);
        stacks.retain(|s| s.count > 0);
        *self.extra_worn.borrow_mut() = Some(ExtraWorn {
            entity,
            tick,
            stacks: stacks.clone(),
        });
        stacks
    }

    /// The acting player's entity id (0 before there is one: no mod's entity has it).
    pub(crate) fn local_entity_id(&self) -> u32 {
        self.player.as_ref().map_or(0, |p| p.entity_id as u32)
    }

    /// The acting player's extra worn stacks.
    pub(crate) fn player_extra_worn(&self) -> Vec<ItemStack> {
        self.extra_worn(self.local_entity_id())
    }

    /// The item the stare checks read as the player's head (`PlayerView::head`, read only by an
    /// enderman's and a creaking's): the head slot, unless a stack a mod wears elsewhere
    /// (`extra_worn_stacks`) is a gaze disguise (`#minecraft:gaze_disguise_equipment`, or what its
    /// item's `is_gaze_disguise` part says) and the head slot is not.
    pub(crate) fn gaze_head(&self) -> Option<Arc<str>> {
        let head = self.armor[0].as_ref().map(|s| s.item.clone());
        self.gaze_head_of(head, self.player_extra_worn())
    }

    /// [`Self::gaze_head`] for any player: its head slot's item and the stacks a mod has it wear
    /// elsewhere.
    pub(crate) fn gaze_head_of(
        &self,
        head: Option<Arc<str>>,
        extra: Vec<ItemStack>,
    ) -> Option<Arc<str>> {
        if extra.is_empty() {
            return head;
        }
        let tag = self
            .res
            .items()
            .item_tags
            .get("minecraft:gaze_disguise_equipment");
        let disguise = |item: &str| {
            crate::item_flags::gaze_disguise(item)
                .unwrap_or_else(|| tag.is_some_and(|tag| tag.contains(item)))
        };
        if head.as_deref().is_some_and(disguise) {
            return head;
        }
        extra
            .into_iter()
            .find(|s| disguise(&s.item))
            .map(|s| s.item)
            .or(head)
    }
}
