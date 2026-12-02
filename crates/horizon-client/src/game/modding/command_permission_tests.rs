#![cfg(test)]
//! A mod command guarded by a permission node (`Command::permission_node`): its level decides
//! until the server selects a permission handler, and then the handler's answer decides.
use mod_api::{
    Command, Flow, Hooks, ModEntry, PermissionContext, PermissionError, PermissionHandler,
    PermissionNode, PermissionValue, PlayerRef, RegisterCommandsEvent, Registrar,
    RegistrationContext, RunModCommandEvent, ServerHost,
};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

static GRANT: AtomicBool = AtomicBool::new(false);
static RUNS: AtomicUsize = AtomicUsize::new(0);

/// Grants `garden.home` when `GRANT` says so, whatever the player's level.
struct Policy;
impl PermissionHandler for Policy {
    fn permission(
        &self,
        node: &PermissionNode,
        _: u128,
        _: Option<PlayerRef>,
        default: PermissionValue,
        _: &[PermissionContext],
    ) -> Result<PermissionValue, PermissionError> {
        Ok(if node.name == "garden.home" {
            PermissionValue::Bool(GRANT.load(Ordering::Relaxed))
        } else {
            default
        })
    }
}

struct Garden;
#[mod_api::__subscriptions]
impl Hooks for Garden {
    fn register(&self, r: &mut dyn Registrar, _: &RegistrationContext) {
        r.register_permission_node(PermissionNode::level("garden.home", 3))
            .unwrap();
        r.register_permission_handler("policy", Arc::new(Policy))
            .unwrap();
    }
    fn register_commands(&self, _: &mut dyn ServerHost, event: &mut RegisterCommandsEvent<'_>) {
        event
            .commands
            .push(Command::op("home", 3).permission_node("garden.home"));
    }
    fn run_mod_command(&self, _: &mut dyn ServerHost, _: &mut RunModCommandEvent<'_>) -> Flow {
        RUNS.fetch_add(1, Ordering::Relaxed);
        Flow::Cancel
    }
}

#[test]
#[ignore = "daily"]
fn a_command_node_defers_to_the_level_until_a_handler_is_selected() {
    crate::game::in_own_process(
        "game::command_permission_tests::a_command_node_defers_to_the_level_until_a_handler_is_selected",
        isolated,
    );
}

fn isolated() {
    let mods: mod_api::Mods = vec![ModEntry::new("garden", Box::new(Garden))].into();
    mod_platform::testing::with_mods(mods.clone(), || {
        crate::game::api_values::install_parts(&mods).unwrap();
        super::native_guest_turn_tests::with_guests(|game| {
            game.build_registries();
            game.register_native_commands();
            let hub = &mut game.lan.as_mut().unwrap().hub;
            hub.guests.update_all(|g| g.permission = 0);
            let home = |game: &mut crate::game::Game<'_>| {
                game.as_guest(12, |game| game.run_command("home")).unwrap()
            };
            // No handler: the usage's level 3 keeps a level 0 player out.
            GRANT.store(true, Ordering::Relaxed);
            assert!(!home(game));
            assert_eq!(RUNS.load(Ordering::Relaxed), 0);
            // A selected handler decides, whatever the level.
            game.lan.as_mut().unwrap().hub.permission_handler = Some("garden:policy".into());
            game.native_commands.refresh = true;
            game.register_native_commands();
            assert!(home(game), "granted at level 0");
            assert_eq!(RUNS.load(Ordering::Relaxed), 1);
            GRANT.store(false, Ordering::Relaxed);
            assert!(!home(game), "refused by the handler");
            assert_eq!(RUNS.load(Ordering::Relaxed), 1);
            // The refused path leaves that player's tree, and comes back once granted.
            let refused = |game: &mut crate::game::Game<'_>| {
                game.native_filter_commands(Some(12));
                let hub = &game.lan.as_ref().unwrap().hub;
                hub.guest(12).unwrap().refused_command_paths.clone()
            };
            assert_eq!(refused(game), [vec!["home".to_owned()]]);
            GRANT.store(true, Ordering::Relaxed);
            assert!(refused(game).is_empty());
        });
    });
}
