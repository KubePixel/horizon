#![cfg(test)]
//! A permission handler the compiled guest registers answers the game's queries once the server
//! selects it, across the wasm boundary, as a native one does (`permission_nodes_tests`).
use mod_api::{PermissionKind, PermissionValue};

const OBSERVER: &str = "wasm_permission_observer";

/// Turns the fixture's permission cases on; it listens to nothing.
struct Observer;
#[mod_api::__subscriptions]
impl mod_api::Hooks for Observer {}

#[test]
#[ignore = "needs prepared resources and compiled HORIZON_WASM_FIXTURE/HORIZON_WASM_STD"]
fn a_compiled_guests_permission_handler_answers_when_selected() {
    const NAME: &str =
        "game::permission_wasm_tests::a_compiled_guests_permission_handler_answers_when_selected";
    if super::native_entity_refs::tests::run_fresh_cases(
        NAME,
        "HORIZON_PERMISSION_WASM_CHILD",
        &["policy"],
    ) {
        return;
    }
    horizon_guest_stack::run_on_guest_stack(|| {
        let mut mods = super::block_entity_tick_reply_tests::wasm_mods_with(&[OBSERVER]);
        mods.push(mod_api::ModEntry::new(OBSERVER, Box::new(Observer)));
        let mods: mod_api::Mods = mods.into();
        mod_platform::testing::with_mods(mods.clone(), || {
            crate::game::api_values::install_parts(&mods).unwrap();
            super::native_entity_refs::tests::with_game(|game| {
                // A guest brings the hub the selection lives on.
                crate::game::native_player_death::tests::add_guest(game);
                let (favoured, other) = (0x0c, 0x0d);
                let home = |game: &crate::game::Game<'_>, uuid| {
                    game.server_permission(uuid, "wasm_fixture.home", PermissionKind::Bool)
                };
                // The guest's resolver answers its node: ten times the level.
                game.lan.as_mut().unwrap().hub.ops.insert(other, 2);
                assert_eq!(
                    game.server_permission(other, "wasm_fixture.tens", PermissionKind::Int),
                    Ok(PermissionValue::Int(20))
                );
                // Not selected: the node's default (level 4) refuses both.
                assert_eq!(home(game, favoured), Ok(PermissionValue::Bool(false)));
                game.lan.as_mut().unwrap().hub.permission_handler =
                    Some("wasm_fixture:policy".into());
                assert_eq!(home(game, favoured), Ok(PermissionValue::Bool(true)));
                assert_eq!(home(game, other), Ok(PermissionValue::Bool(false)));
                assert_eq!(
                    game.server_permission(other, "wasm_fixture.title", PermissionKind::String),
                    Ok(PermissionValue::String("d".into()))
                );
            });
        });
    });
}
