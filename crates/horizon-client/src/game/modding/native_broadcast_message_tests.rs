//! `broadcast_message` sees the engine's own server-wide system lines
//! (`PlayerList.broadcastSystemMessage`), not just a mod's broadcasts.

use super::native_guest_turn_tests::with_guests;
use horizon_client::lan::{Out, PlayerSender};
use horizon_protocol::{buf::Reader, packets::play::Clientbound};
use mod_api::{BroadcastMessageEvent, Flow, Hooks, Host, ModEntry, Mods, Text, text::TextContent};
use std::sync::{Arc, Mutex, mpsc::Receiver};

/// Rewrites a leave line and drops a `/random roll`, noting each key it heard.
struct Editor(Arc<Mutex<Vec<String>>>);
#[mod_api::__subscriptions]
impl Hooks for Editor {
    fn broadcast_message(&self, _: &dyn Host, event: &mut BroadcastMessageEvent<'_>) -> Flow {
        let TextContent::Translatable { key, .. } = &event.line.content else {
            return Flow::Continue;
        };
        self.0.lock().unwrap().push(key.clone());
        match key.as_str() {
            "multiplayer.player.left" => {
                *event.line = Text::literal("robot was carried off");
                Flow::Continue
            }
            "commands.random.roll" => Flow::Cancel,
            _ => Flow::Continue,
        }
    }
}

fn listen(game: &mut super::Game<'_>, conn: u32) -> Receiver<Out> {
    let (tx, rx) = std::sync::mpsc::channel();
    game.lan.as_mut().unwrap().hub.update_guest(conn, |guest| {
        guest.sender = PlayerSender::new(tx, Arc::default())
    });
    rx
}

/// The system chat lines a guest read, in English.
fn system_lines(rx: &Receiver<Out>) -> Vec<String> {
    let lang = [
        ("multiplayer.player.left".into(), "%s left the game".into()),
        ("commands.random.roll".into(), "%s rolled %s (from %s to %s)".into()),
    ]
    .into();
    rx.try_iter()
        .flat_map(|out| match out {
            Out::Packet(body) => vec![body],
            Out::Packets(bodies) => bodies,
            Out::Disconnect(_) => Vec::new(),
        })
        .filter_map(|body| {
            let mut reader = Reader::new(&body);
            let id = reader.varint().unwrap();
            match Clientbound::decode(id, reader.rest()).ok()? {
                Clientbound::SystemChat(chat) if !chat.overlay => {
                    Some(horizon_protocol::text::plain(&chat.content, &lang))
                }
                _ => None,
            }
        })
        .collect()
}

#[test]
#[ignore = "daily"]
fn broadcast_message_changes_a_leave_line_and_drops_a_roll() {
    let heard = Arc::new(Mutex::new(Vec::new()));
    let mods: Mods = vec![ModEntry::new("editor", Box::new(Editor(heard.clone())))].into();
    mod_platform::testing::with_mods(mods, || {
        with_guests(|game| {
            let level = game.level("minecraft:overworld").unwrap();
            game.fake_player(level, 100, "robot").unwrap();
            let observers = [listen(game, 12), listen(game, 13)];

            assert!(game.native_run_command("random roll 1..6"));
            assert!(game.native_run_command("kick robot bye"));
            game.level_pass = Default::default();
            game.tick_lan_packets();
            // Packet draining holds sends until the full tick's flush boundary.
            horizon_client::lan::flush_all(
                game.lan
                    .as_ref()
                    .unwrap()
                    .hub
                    .guests
                    .iter()
                    .map(|g| &g.sender),
            );

            let heard = heard.lock().unwrap();
            assert!(heard.iter().any(|key| key == "commands.random.roll"), "{heard:?}");
            assert!(heard.iter().any(|key| key == "multiplayer.player.left"), "{heard:?}");
            for observer in &observers {
                let lines = system_lines(observer);
                assert!(lines.iter().any(|l| l == "robot was carried off"), "{lines:?}");
                assert!(
                    !lines.iter().any(|l| l.contains("rolled") || l.contains("left the game")),
                    "{lines:?}"
                );
            }
        });
    });
}
