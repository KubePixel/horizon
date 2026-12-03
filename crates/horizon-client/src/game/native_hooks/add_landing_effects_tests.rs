#![cfg(test)]
//! `BlockPart::add_landing_effects` (NeoForge's `IBlockExtension.addLandingEffects`).
use crate::game::native_entity_refs::tests::with_game;
use mod_api::{
    AddLandingEffectsEvent, BlockPart, BlockPos, Flow, Hooks, ModEntry, Registrar,
    RegistrationContext, ServerHost,
};
use std::sync::{Arc, Mutex};

type Asked = Arc<Mutex<Vec<(BlockPos, i32, bool)>>>;
struct OwnCrumbs(Asked);
#[mod_api::horizon_part]
impl BlockPart for OwnCrumbs {
    fn add_landing_effects(
        &self,
        _: &mut dyn ServerHost,
        event: &mut AddLandingEffectsEvent,
    ) -> Flow {
        self.0.lock().unwrap().push((event.pos, event.count, event.entity.is_some()));
        Flow::Cancel
    }
}
struct Register(Asked);
#[mod_api::__subscriptions]
impl Hooks for Register {
    fn register(&self, r: &mut dyn Registrar, _: &RegistrationContext) {
        let block = r.block_key("minecraft:sand");
        r.block_part(block, OwnCrumbs(self.0.clone()));
    }
}

/// A landing on sand asks sand's part, which keeps vanilla's crumbs from being drawn; a landing on
/// stone is not asked.
#[test]
#[ignore = "daily"]
fn a_block_part_can_replace_the_landing_crumbs() {
    let asked = Asked::default();
    let mods: mod_api::Mods =
        vec![ModEntry::new("crumbs", Box::new(Register(asked.clone())))].into();
    mod_platform::testing::with_mods(mods.clone(), || {
        crate::game::api_values::install_parts(&mods).unwrap();
        with_game(|game| {
            let registry = game.pack.assets.registry;
            let sand = registry.default_state("minecraft:sand").unwrap();
            let stone = registry.default_state("minecraft:stone").unwrap();
            assert!(game.landing_effects_handled(sand, [2, 63, 2], 7, Some(1)));
            assert!(!game.landing_effects_handled(stone, [5, 63, 2], 7, Some(1)));
            assert_eq!(*asked.lock().unwrap(), vec![(BlockPos::new(2, 63, 2), 7, true)]);
        });
    });
}
