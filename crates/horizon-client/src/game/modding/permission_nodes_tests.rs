#![cfg(test)]
//! Permission nodes (`Registrar::register_permission_node`, `PlayerRef::permission`): a node
//! answers its default for a player, by their permission level.
use mod_api::{
    Hooks, ModEntry, PermissionContext, PermissionError, PermissionHandler, PermissionKind,
    PermissionNode, PermissionValue, PlayerRef, Registrar, RegistrationContext,
};
use std::sync::Arc;

const FAVOURED: u128 = 0x0c;

/// The garden beds a player may keep: one more than their permission level.
struct Beds;
impl mod_api::PermissionResolver for Beds {
    fn resolve(
        &self,
        _: u128,
        _: Option<PlayerRef>,
        level: u8,
        _: &[PermissionContext],
    ) -> Result<PermissionValue, PermissionError> {
        Ok(PermissionValue::Int(i32::from(level) + 1))
    }
}

/// Lets one UUID harvest at level 0, answers a wrong kind for the plots, and else the default.
struct Policy;
impl PermissionHandler for Policy {
    fn permission(
        &self,
        node: &PermissionNode,
        uuid: u128,
        _: Option<PlayerRef>,
        default: PermissionValue,
        contexts: &[PermissionContext],
    ) -> Result<PermissionValue, PermissionError> {
        Ok(match node.name.as_str() {
            "garden.plant" => PermissionValue::Bool(
                contexts
                    .iter()
                    .any(|c| c.key == "crop" && c.value == PermissionValue::String("wheat".into())),
            ),
            "garden.harvest_rare" if uuid == FAVOURED => PermissionValue::Bool(true),
            "garden.plots" if uuid == FAVOURED => PermissionValue::Bool(true),
            "garden.title" if uuid == FAVOURED => PermissionValue::String("Head gardener".into()),
            _ => default,
        })
    }
}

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
        r.register_permission_node(PermissionNode::value(
            "garden.title",
            PermissionValue::String("Gardener".into()),
        ))
        .unwrap();
        r.register_permission_node(PermissionNode::value(
            "garden.badge",
            PermissionValue::Text(mod_api::Text::literal("Gardener")),
        ))
        .unwrap();
        r.register_permission_node(
            PermissionNode::level("garden.plant", 0).with_context("crop", PermissionKind::String),
        )
        .unwrap();
        r.register_permission_node(PermissionNode::value(
            "garden.beds",
            PermissionValue::Int(0),
        ))
        .unwrap();
        r.register_permission_resolver("garden.beds", PermissionKind::Int, Arc::new(Beds))
            .unwrap();
        r.register_permission_handler("policy", Arc::new(Policy))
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
            // A node's own resolver answers in place of its declared default.
            assert_eq!(
                game.server_permission(op, "garden.beds", PermissionKind::Int),
                Ok(PermissionValue::Int(4)),
                "an offline level 3 operator"
            );
            assert_eq!(
                game.server_permission(stranger, "garden.beds", PermissionKind::Int),
                Ok(PermissionValue::Int(1))
            );
            // A string node answers its string, and is another node than a Boolean of its name.
            assert_eq!(
                game.server_permission(stranger, "garden.title", PermissionKind::String),
                Ok(PermissionValue::String("Gardener".into()))
            );
            assert_eq!(
                game.server_permission(stranger, "garden.title", PermissionKind::Bool),
                Err(PermissionError::Unregistered)
            );
            assert_eq!(
                game.server_permission(stranger, "garden.badge", PermissionKind::Text),
                Ok(PermissionValue::Text(mod_api::Text::literal("Gardener")))
            );
            // A single player or LAN world selects one in its serverconfig file.
            let world = tempfile::tempdir().unwrap();
            game.world_root = world.path().to_path_buf();
            let config = world.path().join("serverconfig");
            std::fs::create_dir_all(&config).unwrap();
            let select = |game: &mut crate::game::Game<'_>, text: &str| {
                std::fs::write(config.join("horizon-server.toml"), text).unwrap();
                game.select_world_permission_handler();
                game.lan.as_ref().unwrap().hub.permission_handler.clone()
            };
            assert_eq!(
                select(
                    game,
                    "[permissions]
handler = \"garden:policy\"
"
                ),
                Some("garden:policy".to_owned())
            );
            assert_eq!(
                select(
                    game,
                    "[permissions]
handler = \"garden:missing\"
"
                ),
                None,
                "an unknown handler leaves the built-in one"
            );
            // A registered handler answers nothing until the server selects it.
            assert_eq!(
                game.server_permission(FAVOURED, "garden.harvest_rare", PermissionKind::Bool),
                Ok(PermissionValue::Bool(false))
            );
            game.lan.as_mut().unwrap().hub.permission_handler = Some("garden:policy".into());
            assert_eq!(
                game.server_permission(FAVOURED, "garden.harvest_rare", PermissionKind::Bool),
                Ok(PermissionValue::Bool(true)),
                "the handler's grant at level 0"
            );
            assert_eq!(
                game.server_permission(stranger, "garden.harvest_rare", PermissionKind::Bool),
                Ok(PermissionValue::Bool(false)),
                "everyone else keeps the default it is given"
            );
            assert_eq!(
                harvest(game),
                Ok(PermissionValue::Bool(true)),
                "an online level 2 player, through their handle"
            );
            assert_eq!(
                game.server_permission(FAVOURED, "garden.plots", PermissionKind::Int),
                Err(PermissionError::Handler),
                "a value of another kind is an error, never a grant"
            );
            // A query's contexts reach the handler only when the node declares them, in kind.
            let plant = |game: &crate::game::Game<'_>, context: PermissionContext| {
                game.server_permission_in(
                    stranger,
                    "garden.plant",
                    PermissionKind::Bool,
                    &[context],
                )
            };
            let crop = |value: PermissionValue| PermissionContext::new("crop", value);
            let wheat = || PermissionValue::String("wheat".into());
            assert_eq!(plant(game, crop(wheat())), Ok(PermissionValue::Bool(true)));
            assert_eq!(
                plant(game, crop(PermissionValue::String("carrot".into()))),
                Ok(PermissionValue::Bool(false))
            );
            assert_eq!(
                plant(game, PermissionContext::new("soil", wheat())),
                Ok(PermissionValue::Bool(false)),
                "an undeclared key is left out"
            );
            assert_eq!(
                plant(game, crop(PermissionValue::Int(1))),
                Ok(PermissionValue::Bool(false)),
                "a value of another kind is left out"
            );
            assert_eq!(
                game.server_permission(FAVOURED, "garden.title", PermissionKind::String),
                Ok(PermissionValue::String("Head gardener".into()))
            );
        });
    });
}
