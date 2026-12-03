#![cfg(test)]
//! Positional render answers (docs/design/mod-api/model-data.md, slice 10): a block part's
//! `should_display_fluid_overlay_at`, `should_hide_adjacent_fluid_face_at` and
//! `block_dynamic_tint_values` are asked on the client thread at the tick's end for a position
//! that is written or requests an update, stored per position in the copy-on-write store, and
//! captured by the job that meshes the section.
use crate::game::native_entity_refs::tests::{run_fresh_cases, with_game_role};
use mod_api::{
    BlockDynamicTintValuesEvent, BlockPart, BlocksEvent, ClientHost, Hooks, Registrar,
    RegistrationContext, ShouldDisplayFluidOverlayAtEvent, ShouldHideAdjacentFluidFaceAtEvent,
};
use std::path::PathBuf;
use std::sync::atomic::{AtomicU32, Ordering};

const BLOCK: &str = "positional_probe:block";
/// The tint the probe's blocks answer with, changed by the test.
static TINT: AtomicU32 = AtomicU32::new(0x11_2233);

struct Probe;
#[mod_api::horizon_part]
impl BlockPart for Probe {
    fn should_display_fluid_overlay_at(
        &self,
        _: &dyn ClientHost,
        event: &mut ShouldDisplayFluidOverlayAtEvent,
    ) {
        // Only the block at x = 5 draws the overlay.
        event.overlay = event.pos.x == 5;
    }
    fn should_hide_adjacent_fluid_face_at(
        &self,
        _: &dyn ClientHost,
        event: &mut ShouldHideAdjacentFluidFaceAtEvent,
    ) {
        event.hidden = event.pos.x == 5 && event.direction == mod_api::Direction::East;
    }
    fn block_dynamic_tint_values(
        &self,
        _: &dyn ClientHost,
        event: &mut BlockDynamicTintValuesEvent<'_>,
    ) {
        event.values.push(TINT.load(Ordering::Relaxed));
    }
}

struct Mod;
#[mod_api::__subscriptions]
impl Hooks for Mod {
    fn register(&self, r: &mut dyn Registrar, _: &RegistrationContext) {
        let block = r.block_key(BLOCK);
        r.block_part(block, Probe);
    }
    fn blocks(&self, _: &RegistrationContext, event: &mut BlocksEvent<'_>) {
        event
            .blocks
            .push(mod_api::Block::new(BLOCK, "minecraft:stone"));
    }
}

fn prepared_root() -> PathBuf {
    let base = PathBuf::from(std::env::var_os("HORIZON_TEST_RESOURCES").unwrap());
    crate::game::mods::content_root(&base, &Default::default())
        .unwrap()
        .prepared()
        .to_path_buf()
}

#[test]
#[ignore = "daily"]
fn a_part_answers_per_position_at_the_ticks_end_and_the_job_captures_it() {
    use crate::game::execution_role::ExecutionRole;
    use horizon_client::chunk::Chunk;
    if run_fresh_cases(
        "game::positional_render_tests::a_part_answers_per_position_at_the_ticks_end_and_the_job_captures_it",
        "HORIZON_POSITIONAL_CHILD",
        &["game"],
    ) {
        return;
    }
    let mods: mod_api::Mods =
        vec![mod_api::ModEntry::new("positional_probe", Box::new(Mod))].into();
    mod_platform::__private::install(mods.clone());
    crate::game::api_values::install_parts(&mods).unwrap();
    with_game_role(prepared_root(), ExecutionRole::Client, |game| {
        game.options.execution_role = ExecutionRole::Client;
        game.streaming
            .insert_remote(&mut game.world, Chunk::empty(0, 0));
        game.refresh_render_visibility();
        assert!(
            !game.world.positional.is_empty(),
            "the states that listen were found"
        );
        let block = game.pack.assets.registry.default_state(BLOCK).unwrap();
        let min_y = game.world.layout().min_y();
        let water = horizon_world::fluid::FluidKind::Water.tick_id() as u16;
        let section = (0, (70 - min_y) >> 4, 0);

        // Writing the block queues it: nothing is asked before the tick's end.
        game.world.set(5, 70, 5, block).unwrap();
        game.world.set(6, 70, 5, block).unwrap();
        assert!(!game.world.model_data.has_model_data());
        game.world.dirty_sections.clear();
        game.flush_model_data_requests();
        let region = game.world.model_data.capture(section, min_y);
        let at5 = region.fluid(5, 70, 5, water).expect("answered for water");
        assert!(at5.overlay, "the block at x = 5 asked for the overlay");
        assert_eq!(
            at5.hidden,
            1 << horizon_core::geometry::Direction::East as u8
        );
        let at6 = region.fluid(6, 70, 5, water).unwrap();
        assert!(
            !at6.overlay && at6.hidden == 0,
            "a position answers for itself"
        );
        assert_eq!(region.tint_values(5, 70, 5), Some(&[0x11_2233][..]));
        assert_eq!(game.world.dirty_sections.len(), 1, "its section remeshes");

        // The same answers again dirty nothing; a request with a new tint remeshes.
        game.world.dirty_sections.clear();
        game.request_model_data_update([5, 70, 5]);
        game.flush_model_data_requests();
        assert_eq!(
            game.world.dirty_sections.len(),
            0,
            "equal answers dirty none"
        );
        TINT.store(0x44_5566, Ordering::Relaxed);
        game.request_model_data_update([5, 70, 5]);
        game.flush_model_data_requests();
        assert_eq!(
            game.world
                .model_data
                .capture(section, min_y)
                .tint_values(5, 70, 5),
            Some(&[0x44_5566][..])
        );
        assert_eq!(game.world.dirty_sections.len(), 1);

        // Replacing the block drops its answers.
        game.world.dirty_sections.clear();
        let air = game.world.air;
        game.world.set(5, 70, 5, air).unwrap();
        game.flush_model_data_requests();
        assert!(
            game.world
                .model_data
                .capture(section, min_y)
                .fluid(5, 70, 5, water)
                .is_none()
        );
        assert!(
            game.world
                .model_data
                .capture(section, min_y)
                .fluid(6, 70, 5, water)
                .is_some()
        );
    });
}
