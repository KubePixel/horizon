#![cfg(test)]
//! `ItemPart::does_sneak_bypass_use` (NeoForge's `IItemExtension.doesSneakBypassUse`): a sneaking
//! player uses the block when both hands' items let them.
use super::Game;
use crate::game::Hit;
use horizon_client::{held::Source, items::ItemStack};
use mod_api::{DoesSneakBypassUseEvent, Hooks, Host, ItemPart, Registrar, RegistrationContext};
use std::sync::Arc;
use winit::keyboard::KeyCode;

/// A wrench: sneaking with it still uses blocks.
#[derive(Clone)]
struct Wrench;

#[mod_api::horizon_part]
impl ItemPart for Wrench {
    fn does_sneak_bypass_use(&self, _: &dyn Host, event: &mut DoesSneakBypassUseEvent<'_>) {
        event.bypass = true;
    }
}

struct Mod;

#[mod_api::__subscriptions]
impl Hooks for Mod {
    fn register(&self, r: &mut dyn Registrar, _: &RegistrationContext) {
        let stick = r.item_key("minecraft:stick");
        r.item_part(stick, Wrench);
    }
}

#[test]
#[ignore = "daily"]
fn a_sneaking_player_uses_a_block_when_both_hands_bypass() {
    crate::game::in_own_process(
        "game::sneak_bypass_tests::a_sneaking_player_uses_a_block_when_both_hands_bypass",
        isolated,
    );
}

fn isolated() {
    use crate::game::native_entity_refs::tests::with_game;
    let mods: mod_api::Mods = vec![mod_api::ModEntry::new("wrench", Box::new(Mod))].into();
    mod_platform::testing::with_mods(mods.clone(), || {
        crate::game::api_values::install_parts(&mods).unwrap();
        with_game(|game| {
            game.options.dedicated = Some(Vec::new());
            game.native_lifecycle
                .begin_open(mod_api::Authority::IntegratedServer);
            game.world = horizon_client::world::World::new(game.res.facts().air, 1);
            game.world
                .chunks
                .insert((0, 0), Arc::new(horizon_client::chunk::Chunk::empty(0, 0)));
            let lever = game
                .pack
                .assets
                .registry
                .default_state("minecraft:lever")
                .unwrap();
            let pos = [4, 64, 4];
            game.world.set(pos[0], pos[1], pos[2], lever).unwrap();
            let hit = Hit {
                pos,
                inside: false,
                face: [0, 1, 0],
                point: [4.5, 64.5, 4.5],
            };
            game.keys.press(KeyCode::ShiftLeft, Source::Keyboard);
            let click = |game: &mut Game<'_>, main: &str, off: Option<&str>| {
                game.world.set(pos[0], pos[1], pos[2], lever).unwrap();
                game.forced_hit = Some(hit);
                game.inventory[game.selected] = Some(ItemStack::new(main, 1));
                game.offhand = off.map(|item| ItemStack::new(item, 1));
                game.use_hand(Some(&hit)).unwrap();
                game.forced_hit = None;
                game.world.block(pos[0], pos[1], pos[2]) != lever
            };
            // Vanilla: sneaking with an item skips the block.
            assert!(!click(game, "minecraft:blaze_rod", None));
            // The wrench bypasses; the empty off hand does too.
            assert!(click(game, "minecraft:stick", None));
            // Both hands must bypass.
            assert!(!click(game, "minecraft:stick", Some("minecraft:blaze_rod")));
            assert!(click(game, "minecraft:stick", Some("minecraft:stick")));
            game.keys.release(&KeyCode::ShiftLeft, Source::Keyboard);
        });
    });
}
