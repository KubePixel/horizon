//! A mod holds the death screen back (`screen_opening` cancels `dead`, as a
//! Mixin on `Gui.setScreen` does): the player stays dead with no screen and the
//! pointer grabbed (no screen frees it), `Gui.tick` asks for the death screen every tick, and the
//! mod's `request_respawn` (`LocalPlayer.respawn`) asks the server to respawn.
use super::tests::connect_menu_test;
use crate::game::{Screen, native_entity_refs::tests::with_client_game};
use horizon_client::{chunk::Chunk, motion::PlayerMotion};
use horizon_core::geometry::Vec3;
use horizon_protocol::connection::ConnReader;
use horizon_protocol::packets::play::{self, Clientbound as C, Serverbound as S};
use mod_api::{ClientHost, Hooks, ModEntry, ScreenOpening, ScreenOpeningEvent};
use std::sync::{
    Arc,
    atomic::{AtomicBool, AtomicUsize, Ordering},
};

/// Cancels every opening of the death screen while `hold` is on, counting the asks.
struct Hold {
    hold: Arc<AtomicBool>,
    asked: Arc<AtomicUsize>,
}
#[mod_api::__subscriptions]
impl Hooks for Hold {
    fn screen_opening(
        &self,
        _host: &dyn ClientHost,
        event: &mut ScreenOpeningEvent<'_>,
    ) -> Option<ScreenOpening> {
        if event.new.id != "dead" {
            return None;
        }
        self.asked.fetch_add(1, Ordering::SeqCst);
        self.hold
            .load(Ordering::SeqCst)
            .then_some(ScreenOpening::Cancel)
    }
}

fn sent(reader: &mut ConnReader) -> Vec<S> {
    reader
        .set_read_timeout(Some(std::time::Duration::from_millis(200)))
        .unwrap();
    let mut packets = Vec::new();
    while let Ok((id, body)) = reader.recv() {
        packets.extend(S::decode(id, &body).ok());
    }
    packets
}

fn login(game: &mut crate::game::Game<'_>) {
    game.handle_packet(C::Login(play::Login {
        player_id: 7,
        hardcore: false,
        levels: vec!["minecraft:overworld".into()],
        max_players: 20,
        chunk_radius: 8,
        simulation_distance: 8,
        reduced_debug_info: false,
        show_death_screen: true,
        limited_crafting: false,
        spawn: play::SpawnInfo {
            dimension_type: 0,
            dimension: "minecraft:overworld".into(),
            seed: 1,
            game_type: 0,
            previous_game_type: None,
            debug: false,
            flat: false,
            last_death: None,
            portal_cooldown: 0,
            sea_level: 63,
        },
        online_mode: false,
        enforces_secure_chat: false,
    }))
    .unwrap();
    game.world
        .chunks
        .insert((0, 0), Arc::new(Chunk::empty(0, 0)));
    game.player = Some(PlayerMotion::new(game.motion, Vec3::new(0.5, 64.0, 0.5)).unwrap());
}

#[test]
#[ignore = "daily"]
fn a_held_death_screen_keeps_the_player_dead_until_the_mod_lets_it_open() {
    let hold = Arc::new(AtomicBool::new(true));
    let asked = Arc::new(AtomicUsize::new(0));
    let mods = vec![ModEntry::new(
        "hold",
        Box::new(Hold {
            hold: hold.clone(),
            asked: asked.clone(),
        }),
    )]
    .into();
    mod_platform::testing::with_mods(mods, || {
        with_client_game(|game| {
            let (mut reader, _server) = connect_menu_test(game);
            login(game);
            assert!(!game.request_respawn(), "a living player is not respawned");
            game.handle_packet(C::SetHealth(play::SetHealth {
                health: 0.0,
                food: 20,
                saturation: 5.0,
            }))
            .unwrap();
            game.handle_packet(C::PlayerCombatKill(play::PlayerCombatKill {
                id: 7,
                message: horizon_core::nbt::Tag::String("Steve fell".into()),
            }))
            .unwrap();
            // Held: no screen (so the pointer stays the world's), the player dead.
            assert_eq!(game.screen, Screen::Playing);
            assert!(game.player.as_ref().unwrap().health.dead_or_dying());
            let before = asked.load(Ordering::SeqCst);
            // Gui.tick asks again every tick while the player is dead.
            game.tick_in_bed_chat();
            game.tick_in_bed_chat();
            assert_eq!(asked.load(Ordering::SeqCst), before + 2);
            assert_eq!(game.screen, Screen::Playing);
            sent(&mut reader);
            // LocalPlayer.respawn: PERFORM_RESPAWN (action 0).
            assert!(game.request_respawn());
            assert!(
                sent(&mut reader)
                    .iter()
                    .any(|p| matches!(p, S::ClientCommand(c) if c.action == 0))
            );
            // Let go: the next tick opens it as `Gui.setScreen(null)` does,
            // `new DeathScreen(null, ..)`: the cause went with the screen the mod refused.
            hold.store(false, Ordering::SeqCst);
            game.tick_in_bed_chat();
            assert_eq!(game.screen, Screen::Dead);
            assert!(game.ui.death_text.is_none());
            // A kill message now replaces it with a screen that shows its cause, drawn
            // in the screen's own pass (a cancelled `screen_render_pre` hides it).
            game.handle_packet(C::PlayerCombatKill(play::PlayerCombatKill {
                id: 7,
                message: horizon_core::nbt::Tag::String("Steve fell".into()),
            }))
            .unwrap();
            assert_eq!(
                game.ui.death_text.as_ref().map(|t| t.plain()),
                Some("Steve fell".to_owned())
            );
        });
    });
}
