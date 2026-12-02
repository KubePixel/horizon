#![cfg(test)]
//! Permission nodes (`Registrar::register_permission_node`, `PlayerRef::permission`): a node
//! answers its default for a player, by their permission level.
use mod_api::{
    Hooks, ModEntry, PermissionError, PermissionKind, PermissionNode, PermissionValue, Registrar,
    RegistrationContext,
};

struct Mod;

#[mod_api::__subscriptions]
impl Hooks for Mod {
    fn register(&self, r: &mut dyn Registrar, _: &RegistrationContext) {
        r.register_permission_node(PermissionNode::level("garden.harvest_rare", 2))
            .unwrap();
        r.register_permission_node(PermissionNode::value(
            "garden.plots",
            PermissionValue::Int(3),
        ))
        .unwrap();
    }
}

#[test]
#[ignore = "daily"]
fn a_node_answers_its_default_by_the_players_level() {
    crate::game::in_own_process(
        "game::permission_nodes_tests::a_node_answers_its_default_by_the_players_level",
        isolated,
    );
}

fn isolated() {
    use crate::game::native_entity_refs::tests::with_game;
    let mods: mod_api::Mods = vec![ModEntry::new("garden", Box::new(Mod))].into();
    mod_platform::testing::with_mods(mods.clone(), || {
        crate::game::api_values::install_parts(&mods).unwrap();
        with_game(|game| {
            let player = crate::game::native_player_death::tests::add_guest(game);
            let harvest = |game: &crate::game::Game<'_>| {
                player.permission(game, "garden.harvest_rare", PermissionKind::Bool)
            };
            game.lan
                .as_mut()
                .unwrap()
                .hub
                .guests
                .update(0, |g| g.permission = 0);
            assert_eq!(harvest(game), Ok(PermissionValue::Bool(false)));
            game.lan
                .as_mut()
                .unwrap()
                .hub
                .guests
                .update(0, |g| g.permission = 2);
            assert_eq!(harvest(game), Ok(PermissionValue::Bool(true)));
            assert_eq!(
                player.permission(&*game, "garden.plots", PermissionKind::Int),
                Ok(PermissionValue::Int(3))
            );
            // By UUID: an online player's own level, an operator's from the list, else 0.
            let online = player.uuid();
            assert_eq!(
                game.server_permission(online, "garden.harvest_rare", PermissionKind::Bool),
                Ok(PermissionValue::Bool(true))
            );
            let (op, stranger) = (0x0a, 0x0b);
            game.lan.as_mut().unwrap().hub.ops.insert(op, 3);
            assert_eq!(
                game.server_permission(op, "garden.harvest_rare", PermissionKind::Bool),
                Ok(PermissionValue::Bool(true)),
                "an offline operator"
            );
            assert_eq!(
                game.server_permission(stranger, "garden.harvest_rare", PermissionKind::Bool),
                Ok(PermissionValue::Bool(false)),
                "an offline player off the list"
            );
            assert_eq!(
                game.server_permission(stranger, "garden.plots", PermissionKind::Int),
                Ok(PermissionValue::Int(3))
            );
            // A name of another kind, or no node at all, is an error, never a grant.
            assert_eq!(
                player.permission(&*game, "garden.plots", PermissionKind::Bool),
                Err(PermissionError::Unregistered)
            );
            assert_eq!(
                player.permission(&*game, "garden.nothing", PermissionKind::Bool),
                Err(PermissionError::Unregistered)
            );
        });
    });
}
