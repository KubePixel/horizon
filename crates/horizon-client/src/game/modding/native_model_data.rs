//! Model data of mod block entities (`docs/design/mod-api/model-data.md`, slice 2): the property
//! registration, `request_model_data_update`, and the tick-end pass that asks `block_model_data`
//! for each requesting copy and remeshes the sections whose data changed.

use super::Game;
use horizon_client::containers::BlockEntity;
use horizon_client::model_data;
use mod_api::__private::game::RegistrationContextNew;
use mod_api::{ModelEntry, ModelProperty, ModelPropertyRegistry};

use super::api_values::TryIntoApi;

/// The native mods' model properties (`native_register_model_properties`), data models and
/// model selectors, kept once at start.
pub(super) fn register_model_properties(role: super::execution_role::ExecutionRole) {
    if !role.is_client() {
        return;
    }
    let mut properties: Vec<ModelProperty> = Vec::new();
    Game::native_register_model_properties(&mod_api::RegistrationContext::new(), &mut properties);
    let mut registry = ModelPropertyRegistry::default();
    for property in properties {
        if let Err(error) = registry.register(property) {
            log::warn!("Horizon: a model property is left out: {error:?}");
        }
    }
    model_data::install_properties(registry);
    let mut models = Vec::new();
    Game::native_register_data_models(&mod_api::RegistrationContext::new(), &mut models);
    model_data::install_data_models(models);
    let mut selectors = mod_api::ModelSelectorRegistry::default();
    Game::native_register_model_selectors(&mod_api::RegistrationContext::new(), &mut selectors);
    model_data::install_selectors(selectors.into_selectors());
    let mut rules = Vec::new();
    Game::native_register_face_hiding(&mod_api::RegistrationContext::new(), &mut rules);
    let mut hiders = mod_api::FaceHiderRegistry::default();
    Game::native_register_face_hiders(&mod_api::RegistrationContext::new(), &mut hiders);
    horizon_client::mesher::face_hiding::install(rules, hiders.into_hiders());
}

use mod_api::HookId;

impl Game<'_> {
    /// Asks the parts of the block at `pos` for their positional answers (the fluid overlay and
    /// hidden faces for every fluid, the dynamic tint values), each starting from the per-state
    /// answer the tables hold, and stores them; a block with no such part loses any it had.
    fn ask_positional_answers(&mut self, pos: (i32, i32, i32)) {
        use crate::game::api_values::block_state::block_listens;
        use horizon_client::model_data::FluidAnswer;
        let state = self.world.block(pos.0, pos.1, pos.2);
        let block_pos = horizon_core::position::BlockPos::new(pos.0, pos.1, pos.2);
        let overlay_at = block_listens(HookId::ShouldDisplayFluidOverlayAt, state);
        let hide_at = block_listens(HookId::ShouldHideAdjacentFluidFaceAt, state);
        let mut answers: Vec<(u16, FluidAnswer)> = Vec::new();
        if overlay_at || hide_at {
            let tables = &self.pack.context.part_tables;
            let vanilla = self.pack.context.tables.vanilla_fluid_overlay(state.0);
            for (id, fluid) in super::native_part_tables::asked_fluids()
                .into_iter()
                .enumerate()
            {
                let Some(fluid) = fluid else { continue };
                let kind = horizon_world::fluid::FluidKind::from_tick_id(id as u32)
                    .expect("asked fluids are real kinds");
                let mut overlay = tables.fluid_overlay(state.0, kind, vanilla);
                if overlay_at {
                    self.native_should_display_fluid_overlay_at(
                        state,
                        block_pos,
                        fluid,
                        &mut overlay,
                    );
                }
                let mut hidden = 0u8;
                for direction in horizon_core::geometry::Direction::ALL {
                    let mut face = tables.hides_fluid_face(state.0, kind, direction);
                    if hide_at {
                        self.native_should_hide_adjacent_fluid_face_at(
                            state,
                            block_pos,
                            direction,
                            fluid,
                            &mut face,
                        );
                    }
                    hidden |= u8::from(face) << direction as u8;
                }
                answers.push((id as u16, FluidAnswer { overlay, hidden }));
            }
        }
        self.world.set_fluid_answers(pos, &answers);
        let mut values = Vec::new();
        if block_listens(HookId::BlockDynamicTintValues, state) {
            self.native_block_dynamic_tint_values(state, block_pos, &mut values);
        }
        self.world.set_tint_values(pos, &values);
    }

    /// `IBlockEntityExtension.requestModelDataUpdate`: ask the block entity at `pos` for its model
    /// data again at the end of the tick. Nothing is kept while no mod registered a property.
    pub(super) fn request_model_data_update(&mut self, pos: [i32; 3]) {
        self.request_model_data((pos[0], pos[1], pos[2]));
    }

    /// `LevelExtractor.setBlocksDirty`: remesh the loaded sections the box grown by one reaches.
    pub(super) fn set_blocks_dirty(&mut self, min: [i32; 3], max: [i32; 3]) {
        self.world.set_blocks_dirty(min, max);
    }

    /// `ILevelExtension.getModelDataManager().getAt(pos)`: the data stored for the block at `pos`.
    pub(super) fn level_model_data(&self, pos: [i32; 3]) -> Vec<ModelEntry> {
        let min_y = self.world.layout().min_y();
        match (
            self.world.model_data.get(pos[0], pos[1], pos[2], min_y),
            model_data::properties(),
        ) {
            (Some(data), Some(registry)) => data.to_entries(registry),
            _ => Vec::new(),
        }
    }

    /// Queues `pos` for the tick-end pass; a no-op when no mod registered a model property or
    /// answers `block_aux_light` or a positional hook.
    pub(in crate::game) fn request_model_data(&mut self, pos: (i32, i32, i32)) {
        if model_data::properties().is_some()
            || mod_api::__private::has_part_hook(mod_api::HookId::BlockAuxLight)
            || super::native_render_visibility::positional_hooked()
        {
            self.world.model_data.request(pos);
        }
    }

    /// The tick-end pass: for each position that asked, one `native_block_model_data` answer,
    /// canonicalised by the registry and stored, and one `native_block_aux_light` answer. Changed
    /// data dirties the sections that can show it (the neighbours too on a border, unless no
    /// property set is `neighbour_visible`), changed aux light the 26 sections around; equal
    /// answers dirty none; a position that has no mod block entity any more loses both.
    pub(in crate::game) fn flush_model_data_requests(&mut self) {
        if !self.world.model_data.has_requests() {
            return;
        }
        let requests = self.world.model_data.take_requests();
        let registry = model_data::properties();
        let data_hooked = registry.is_some()
            && mod_api::__private::has_part_hook(mod_api::HookId::BlockModelData);
        let aux_hooked = mod_api::__private::has_part_hook(mod_api::HookId::BlockAuxLight);
        let block_hooked = registry.is_some()
            && mod_api::__private::has_scoped_hook(mod_api::HookId::BlockStateModelData);
        let positional = super::native_render_visibility::positional_hooked();
        if !data_hooked && !aux_hooked && registry.is_none() && !positional {
            return;
        }
        for pos in requests {
            let [x, y, z] = [pos.0, pos.1, pos.2];
            let mut entries: Vec<ModelEntry> = Vec::new();
            let mut aux: Option<u8> = None;
            if (data_hooked || aux_hooked)
                && let Some(BlockEntity::Mod(entity)) = self.world.block_entities.get(&pos)
            {
                match entity.try_into_api() {
                    Ok(api) => {
                        let state = self.world.block(x, y, z);
                        let block = &self.res.facts().get(state).name;
                        if data_hooked {
                            self.native_block_model_data(
                                [x, y, z],
                                block,
                                state,
                                &api,
                                &mut entries,
                            );
                        }
                        if aux_hooked {
                            self.native_block_aux_light([x, y, z], block, state, &api, &mut aux);
                        }
                    }
                    Err(error) => log::warn!(
                        "Horizon: the copy at {x} {y} {z} has no snapshot for its model data: {error:?}"
                    ),
                }
            }
            // `IBlockExtension.getModelData`: the block supplements its entity's answer.
            let state = self.world.block(x, y, z);
            if block_hooked
                && crate::game::api_values::block_state::block_listens(
                    mod_api::HookId::BlockStateModelData,
                    state,
                )
            {
                let mut added = Vec::new();
                self.native_block_state_model_data(
                    state,
                    horizon_core::position::BlockPos::new(x, y, z),
                    &mut added,
                );
                entries.retain(|e| added.iter().all(|a| a.property != e.property));
                entries.extend(added);
            }
            if positional {
                self.ask_positional_answers(pos);
            }
            if aux_hooked || self.world.model_data.aux(x, y, z, self.world.layout().min_y()).is_some() {
                self.world.set_aux_light(pos, aux);
            }
            let Some(registry) = registry else {
                continue;
            };
            let data = match registry.build(entries) {
                Ok(data) => Some(data),
                Err(error) => {
                    log::warn!("Horizon: model data at {x} {y} {z} is dropped: {error:?}");
                    None
                }
            };
            let min_y = self.world.layout().min_y();
            let visible = |d: &mod_api::ModelData| {
                d.entries()
                    .iter()
                    .any(|(id, _)| registry.property(*id).is_some_and(|p| p.neighbour_visible))
            };
            let neighbours = data.as_ref().is_some_and(visible)
                || self
                    .world
                    .model_data
                    .get(x, y, z, min_y)
                    .is_some_and(visible);
            self.world.set_model_data(pos, data, neighbours);
        }
    }
}
