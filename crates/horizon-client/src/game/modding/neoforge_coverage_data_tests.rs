//! Behaviour tests for the "data and other" units of
//! `docs/design/mod-api/test-packages/data-and-other.md`: a test mod listens through the real
//! route, the engine runs its own code path, and each test asserts what the engine did with the
//! answer (a cancelled action did not happen).
use super::Game;
use crate::game::InteractTarget;
use crate::game::native_entity_refs::tests::with_game;
use horizon_client::{
    items::ItemStack,
    mobs::Mob,
    chunk::Chunk,
    containers::BlockEntity,
    motion::PlayerMotion,
    signs::SignData,
};
use horizon_core::{
    geometry::Vec3,
    position::{BlockPos, ChunkPos},
};
use mod_api::{Flow, Hooks, ServerHost};
use std::sync::{
    Arc, Mutex,
    atomic::{AtomicBool, Ordering},
};

/// What a listener heard, and whether it cancels what it hears.
#[derive(Clone, Default)]
struct Probe {
    heard: Arc<Mutex<Vec<String>>>,
    cancel: Arc<AtomicBool>,
    /// The next server tick's `server_tick` hook schedules `(delay_ticks, token)`.
    plan: Arc<Mutex<Option<(u32, u64)>>>,
}

impl Probe {
    fn say(&self, line: impl Into<String>) -> Flow {
        self.heard.lock().unwrap().push(line.into());
        if self.cancel.load(Ordering::Relaxed) {
            Flow::Cancel
        } else {
            Flow::Continue
        }
    }
    fn cancels(&self, on: bool) {
        self.cancel.store(on, Ordering::Relaxed);
    }
    fn take(&self) -> Vec<String> {
        std::mem::take(&mut *self.heard.lock().unwrap())
    }
}

struct Listener(Probe);

#[mod_api::__subscriptions]
impl Hooks for Listener {
    fn difficulty_changed(
        &self,
        _: &mut dyn ServerHost,
        event: &mut mod_api::DifficultyChangedEvent<'_>,
    ) {
        self.0
            .say(format!("difficulty {} {}", event.from, event.to));
    }
    fn thunder_change(
        &self,
        _: &mut dyn ServerHost,
        event: &mut mod_api::ThunderChangeEvent<'_>,
    ) -> Flow {
        self.0.say(format!("thunder {}", event.thundering))
    }
    fn tnt_primed(
        &self,
        _: &mut dyn ServerHost,
        event: &mut mod_api::TntPrimedEvent,
    ) -> Flow {
        self.0.say(format!("tnt {:?}", event.pos))
    }
    fn leaves_decay(
        &self,
        _: &dyn mod_api::LevelHost,
        event: &mut mod_api::LeavesDecayEvent,
    ) -> Flow {
        self.0.say(format!("leaves {:?}", event.pos))
    }
    fn moisture_change(
        &self,
        _: &dyn mod_api::LevelHost,
        event: &mut mod_api::MoistureChangeEvent,
    ) -> Flow {
        self.0
            .say(format!("moisture {:?} {} {}", event.pos, event.from, event.to))
    }
    fn sponge_absorb(&self, _: &dyn mod_api::LevelHost, event: &mut mod_api::SpongeAbsorbEvent) {
        self.0.say(format!("sponge {:?}", event.pos));
    }
    fn sign_changed(
        &self,
        _: &mut dyn ServerHost,
        event: &mut mod_api::SignChangedEvent<'_>,
    ) -> Flow {
        self.0.say(format!("sign {:?} {}", event.pos, event.lines.join("|")))
    }
    fn hanging_place(
        &self,
        _: &mut dyn ServerHost,
        event: &mut mod_api::HangingPlaceEvent<'_>,
    ) -> Flow {
        self.0
            .say(format!("hang {} {} {:?}", event.name, event.kind, event.pos))
    }
    fn custom_click_action(
        &self,
        _: &mut dyn ServerHost,
        event: &mut mod_api::CustomClickActionEvent<'_>,
    ) -> Flow {
        self.0
            .say(format!("click {} {} {}", event.name, event.id, event.payload.is_some()))
    }
    fn sculk_bloom(&self, _: &mut dyn ServerHost, event: &mut mod_api::SculkBloomEvent<'_>) {
        self.0.say(format!("bloom {} {:?}", event.dimension, event.pos));
    }
    fn furnace_burn(&self, _: &mut dyn ServerHost, event: &mut mod_api::FurnaceBurnEvent<'_>) {
        self.0.say(format!("burn {:?} {}", event.pos, event.fuel));
    }
    fn creeper_ignite(&self, _: &mut dyn ServerHost, event: &mut mod_api::CreeperIgniteEvent<'_>) {
        self.0.say(format!("ignite {} {} {}", event.entity, event.player, event.item));
    }
    fn creeper_power(&self, _: &mut dyn ServerHost, event: &mut mod_api::CreeperPowerEvent) {
        self.0.say(format!("power {} {:?}", event.entity, event.lightning));
    }
    fn server_tick(&self, host: &mut dyn ServerHost, _: &mut mod_api::ServerTickEvent<'_>) {
        let plan = self.0.plan.lock().unwrap().take();
        if let Some((delay, token)) = plan {
            let id = host.schedule_task(delay, token).expect("a mod may schedule in its hook");
            self.0.say(format!("scheduled {}", id.0));
        }
    }
    fn scheduled_task(&self, _: &mut dyn ServerHost, event: &mut mod_api::ScheduledTaskEvent<'_>) {
        self.0
            .say(format!("task {} {} {}", event.id.0, event.owner, event.token));
    }
}

fn with_probe(test: impl FnOnce(&mut Game<'_>, &Probe)) {
    let probe = Probe::default();
    let mods: mod_api::Mods = vec![mod_api::ModEntry::new(
        "coverage",
        Box::new(Listener(probe.clone())),
    )]
    .into();
    crate::game::api_values::install_parts(&mods).unwrap();
    mod_platform::testing::with_mods(mods, || {
        with_game(|game| {
            let scratch = std::env::temp_dir().join(format!(
                "horizon-coverage-data-{}-{:?}",
                std::process::id(),
                std::thread::current().id()
            ));
            std::fs::create_dir_all(&scratch).unwrap();
            game.world_root = scratch.clone();
            game.player = Some(PlayerMotion::new(game.motion, Vec3::new(8.5, 64.0, 12.5)).unwrap());
            game.build_registries();
            game.set_allow_commands(true);
            game.world
                .chunks
                .insert((0, 0), Arc::new(Chunk::empty(0, 0)));
            game.block_ticks
                .add_empty_chunk(ChunkPos::new(0, 0))
                .unwrap();
            test(game, probe_ref(&probe));
            std::fs::remove_dir_all(scratch).ok();
        })
    });
}

fn probe_ref(probe: &Probe) -> &Probe {
    probe
}

fn command(game: &mut Game<'_>, line: &str) {
    assert!(game.run_command(line), "{line}");
}

fn block_at(game: &Game<'_>, pos: [i32; 3]) -> String {
    let state = game.world.block(pos[0], pos[1], pos[2]);
    game.pack
        .assets
        .registry
        .state(state)
        .unwrap()
        .name
        .to_string()
}

fn random_tick(game: &mut Game<'_>, pos: BlockPos) {
    game.with_level(|b, level, ticks| b.random_tick(level, ticks, pos));
}

#[test]
#[ignore = "daily"]
fn a_mod_hears_the_difficulty_change_and_not_a_repeat() {
    with_probe(|game, probe| {
        command(game, "difficulty hard");
        assert_eq!(game.ui.difficulty, 3);
        let heard = probe.take();
        assert_eq!(heard.len(), 1, "{heard:?}");
        assert!(heard[0].ends_with(" hard"), "{heard:?}");
        // The same difficulty again is no change: nobody is told.
        game.run_command("difficulty hard");
        assert!(probe.take().is_empty());
        command(game, "difficulty easy");
        assert_eq!(game.ui.difficulty, 1);
        assert_eq!(probe.take(), ["difficulty hard easy"]);
    });
}

#[test]
#[ignore = "daily"]
fn a_mod_cancels_a_thunder_change_and_the_sky_stays_clear() {
    with_probe(|game, probe| {
        probe.cancels(true);
        command(game, "weather thunder");
        assert!(probe.take().iter().any(|line| line == "thunder true"));
        assert!(!game.world.weather.thundering, "a cancelled change keeps the old state");
        probe.cancels(false);
        command(game, "weather thunder");
        assert!(game.world.weather.thundering);
        assert!(probe.take().iter().any(|line| line == "thunder true"));
    });
}

#[test]
#[ignore = "daily"]
fn a_mod_cancels_tnt_being_primed_by_a_redstone_signal() {
    with_probe(|game, probe| {
        command(game, "setblock 5 64 5 minecraft:tnt");
        probe.cancels(true);
        command(game, "setblock 6 64 5 minecraft:redstone_block");
        assert_eq!(probe.take(), ["tnt [5, 64, 5]"]);
        assert_eq!(block_at(game, [5, 64, 5]), "minecraft:tnt");
        assert!(game.tnts.is_empty(), "a cancelled prime lights no fuse");
        // Powered again with no cancel: the block turns into a primed entity.
        command(game, "setblock 6 64 5 minecraft:air");
        probe.cancels(false);
        command(game, "setblock 6 64 5 minecraft:redstone_block");
        assert_eq!(probe.take().len(), 1);
        assert_eq!(block_at(game, [5, 64, 5]), "minecraft:air");
        assert_eq!(game.tnts.len(), 1);
    });
}

#[test]
#[ignore = "daily"]
fn a_mod_cancels_leaves_decaying_at_distance_seven() {
    with_probe(|game, probe| {
        let leaves = "setblock 3 64 3 minecraft:oak_leaves[distance=7,persistent=false]";
        command(game, leaves);
        probe.cancels(true);
        random_tick(game, BlockPos::new(3, 64, 3));
        assert_eq!(probe.take(), ["leaves BlockPos { x: 3, y: 64, z: 3 }"]);
        assert_eq!(block_at(game, [3, 64, 3]), "minecraft:oak_leaves");
        probe.cancels(false);
        random_tick(game, BlockPos::new(3, 64, 3));
        assert_eq!(probe.take().len(), 1);
        assert_eq!(block_at(game, [3, 64, 3]), "minecraft:air");
    });
}

#[test]
#[ignore = "daily"]
fn a_mod_cancels_farmland_drying_one_step() {
    with_probe(|game, probe| {
        command(game, "setblock 4 64 4 minecraft:farmland[moisture=3]");
        let moisture = |game: &Game<'_>| {
            let state = game.world.block(4, 64, 4);
            game.pack.assets.registry.state(state).unwrap().properties["moisture"].to_string()
        };
        probe.cancels(true);
        random_tick(game, BlockPos::new(4, 64, 4));
        assert_eq!(
            probe.take(),
            ["moisture BlockPos { x: 4, y: 64, z: 4 } 3 2"]
        );
        assert_eq!(moisture(game), "3");
        probe.cancels(false);
        random_tick(game, BlockPos::new(4, 64, 4));
        assert_eq!(probe.take().len(), 1);
        assert_eq!(moisture(game), "2");
    });
}

#[test]
#[ignore = "daily"]
fn a_mod_hears_a_sponge_absorb_water_and_the_sponge_turns_wet() {
    with_probe(|game, probe| {
        command(game, "setblock 3 64 3 minecraft:water");
        command(game, "setblock 4 64 3 minecraft:sponge");
        assert_eq!(probe.take(), ["sponge BlockPos { x: 4, y: 64, z: 3 }"]);
        assert_eq!(block_at(game, [4, 64, 3]), "minecraft:wet_sponge");
        assert_eq!(block_at(game, [3, 64, 3]), "minecraft:air");
        // A sponge with no water near is left dry and nobody hears.
        command(game, "setblock 12 64 3 minecraft:sponge");
        assert!(probe.take().is_empty());
        assert_eq!(block_at(game, [12, 64, 3]), "minecraft:sponge");
    });
}

#[test]
#[ignore = "daily"]
fn a_mod_task_is_due_on_the_tick_it_was_scheduled_for_and_not_before() {
    with_probe(|game, probe| {
        game.native_lifecycle.world_open_ready().unwrap();
        *probe.plan.lock().unwrap() = Some((2, 77));
        // Tick 1 schedules the task from the mod's server_tick hook: due on tick 3.
        game.native_lifecycle_server_tick_start(true);
        assert_eq!(probe.take(), ["scheduled 1"]);
        game.native_lifecycle_server_tick_start(true);
        assert!(probe.take().is_empty(), "not due on tick 2");
        game.native_lifecycle_server_tick_start(true);
        assert_eq!(probe.take(), ["task 1 coverage 77"]);
        game.native_lifecycle_server_tick_start(true);
        assert!(probe.take().is_empty(), "a task runs once");
    });
}

fn with_guest_probe(test: impl FnOnce(&mut Game<'_>, &Probe)) {
    let probe = Probe::default();
    let mods: mod_api::Mods = vec![mod_api::ModEntry::new(
        "coverage",
        Box::new(Listener(probe.clone())),
    )]
    .into();
    crate::game::api_values::install_parts(&mods).unwrap();
    mod_platform::testing::with_mods(mods, || {
        crate::game::native_guest_turn_tests::with_guests(|game| test(game, &probe));
    });
}

fn sign_text(text: &str) -> horizon_protocol::packets::play::SignUpdate {
    horizon_protocol::packets::play::SignUpdate {
        pos: [2, 4, 3],
        lines: [text.into(), String::new(), String::new(), String::new()],
        front: true,
    }
}

#[test]
#[ignore = "daily"]
fn a_mod_cancels_a_sign_a_guest_wrote_and_the_sign_keeps_its_text() {
    with_guest_probe(|game, probe| {
        let sign_at = || BlockEntity::Sign(SignData {
            allowed_editor: Some(12),
            ..SignData::default()
        });
        game.world.block_entities.insert((2, 4, 3), sign_at());
        let front = |game: &Game<'_>| match game.world.block_entities.get(&(2, 4, 3)) {
            Some(BlockEntity::Sign(sign)) => (sign.front.lines[0].clone(), sign.allowed_editor),
            _ => panic!("the sign is gone"),
        };
        probe.cancels(true);
        game.lan_sign_update(12, sign_text("hello"));
        assert_eq!(probe.take(), ["sign [2, 4, 3] hello|||"]);
        // A cancelled write keeps the old text and closes the editor, as vanilla does.
        assert_eq!(front(game), (String::new(), None));
        // Opened again and not cancelled: the same text goes on the sign.
        game.world.block_entities.insert((2, 4, 3), sign_at());
        probe.cancels(false);
        game.lan_sign_update(12, sign_text("hello"));
        assert_eq!(probe.take().len(), 1);
        assert_eq!(front(game).0, "hello");
    });
}

fn spawn_creeper(game: &mut Game<'_>, at: [f64; 3]) -> u32 {
    game.next_entity += 1;
    let id = game.next_entity;
    let kind = game.res.mob_types().get("minecraft:creeper").unwrap().clone();
    game.mobs
        .push(Mob::new(id, kind, Vec3::new(at[0], at[1], at[2]), 0.0));
    id
}

#[test]
#[ignore = "daily"]
fn a_mod_hears_a_creeper_ignited_with_flint_and_steel() {
    with_probe(|game, probe| {
        game.screen = crate::game::Screen::Playing;
        game.selected = 0;
        let id = spawn_creeper(game, [2.5, 64.0, 2.5]);
        game.inventory[0] = Some(ItemStack::new("minecraft:flint_and_steel", 1));
        let target = InteractTarget {
            id: id as i32,
            location: [0.0, 1.0, 0.0],
        };
        assert!(game.interact_mob(Some(target)).unwrap());
        let player = horizon_client::lan::playerdata::ints_uuid(game.acting_player_uuid());
        assert_eq!(
            probe.take(),
            [format!("ignite {id} {player} minecraft:flint_and_steel")]
        );
        let creeper = game.mobs.iter().find(|m| m.id == id).unwrap();
        assert!(creeper.extra.flag, "the creeper took the spark");
    });
}

#[test]
#[ignore = "daily"]
fn a_mod_hears_lightning_charge_a_creeper() {
    with_probe(|game, probe| {
        let id = spawn_creeper(game, [0.5, 64.0, 0.5]);
        command(game, "summon minecraft:lightning_bolt 0 64 0");
        game.tick_bolts();
        // `/summon` centres integer coordinates on the block, so the bolt is at (0.5, 64, 0.5).
        assert_eq!(probe.take(), [format!("power {id} [0.5, 64.0, 0.5]")]);
        let creeper = game.mobs.iter().find(|m| m.id == id).unwrap();
        assert!(creeper.extra.charged, "the bolt charged the creeper");
    });
}

#[test]
#[ignore = "daily"]
fn a_mod_hears_a_furnace_take_fuel_and_start_burning() {
    use horizon_client::containers::{BlockEntity, Furnace, FurnaceKind};
    use std::collections::HashMap;
    with_probe(|game, probe| {
        let state = game
            .pack
            .assets
            .registry
            .default_state("minecraft:furnace")
            .unwrap();
        let pos = (8, 64, 8);
        game.world.set(pos.0, pos.1, pos.2, state).unwrap();
        let furnace = |lit_remaining| {
            BlockEntity::Furnace(Furnace {
                kind: FurnaceKind::Furnace,
                // A furnace only burns fuel while it has something to smelt.
                items: [
                    Some(ItemStack::new("minecraft:raw_iron", 1)),
                    Some(ItemStack::new("minecraft:coal", 2)),
                    None,
                ],
                lit_remaining,
                lit_total: 1600,
                cooking_timer: 0,
                cooking_total: 200,
                speed: 1.0,
                recipes_used: HashMap::new(),
            })
        };
        game.world.block_entities.insert(pos, furnace(0));
        game.tick_furnace(pos).expect("the furnace ticks");
        assert_eq!(probe.take(), ["burn [8, 64, 8] minecraft:coal"]);
        let Some(BlockEntity::Furnace(f)) = game.world.block_entities.get(&pos) else {
            panic!("no furnace");
        };
        assert!(f.lit_remaining > 0, "the coal lit it");
        assert_eq!(f.items[1].as_ref().map(|s| s.count), Some(1), "one coal burns");
        // A furnace that is already lit burns nothing new and nobody hears it.
        game.world.block_entities.insert(pos, furnace(5));
        game.tick_furnace(pos).expect("the furnace ticks");
        assert!(probe.take().is_empty(), "a lit furnace takes no fuel");
    });
}

#[test]
#[ignore = "daily"]
fn a_mod_hears_a_catalyst_bloom_when_it_takes_a_mobs_experience() {
    with_probe(|game, probe| {
        command(game, "setblock 1 64 1 minecraft:sculk_catalyst");
        command(game, "summon minecraft:pig 1.5 64.0 1.5");
        command(game, "kill @e[type=minecraft:pig]");
        assert_eq!(
            probe.take(),
            [format!("bloom {} [1, 64, 1]", game.dim.id())]
        );
        assert_eq!(block_state_property(game, [1, 64, 1], "bloom"), "true");
    });
}

fn block_state_property(game: &Game<'_>, pos: [i32; 3], key: &str) -> String {
    let state = game.world.block(pos[0], pos[1], pos[2]);
    game.pack.assets.registry.state(state).unwrap().properties[key].to_string()
}

#[test]
#[ignore = "daily"]
fn a_mod_hears_a_guests_custom_click_action_with_its_id_and_payload() {
    use horizon_protocol::packets::configuration::CustomClickAction;
    use horizon_protocol::packets::play::Serverbound;
    with_guest_probe(|game, probe| {
        let name = game.command_guest(12).unwrap().name.clone();
        game.lan_guest_packet(
            12,
            Serverbound::CustomClickAction(CustomClickAction {
                id: "horizon:test".into(),
                payload: None,
            }),
        );
        assert_eq!(
            probe.take(),
            [format!("click {name} horizon:test false")]
        );
    });
}

#[test]
#[ignore = "daily"]
fn a_mod_cancels_a_guest_hanging_an_item_frame_and_none_is_placed() {
    use horizon_protocol::packets::play::{self, Serverbound as S};
    with_guest_probe(|game, probe| {
        let stone = game
            .pack
            .assets
            .registry
            .default_state("minecraft:stone")
            .unwrap();
        // The frame goes on the west face of this wall, at (3, 64, 6).
        game.world
            .chunks
            .insert((0, 0), std::sync::Arc::new(horizon_client::chunk::Chunk::empty(0, 0)));
        game.world.set(4, 64, 6, stone).unwrap();
        game.lan
            .as_mut()
            .unwrap()
            .hub
            .update_guest(12, |g| {
                g.inventory[0] = Some(ItemStack::new("minecraft:item_frame", 1))
            })
            .unwrap();
        let name = game.command_guest(12).unwrap().name.clone();
        let use_frame = |game: &mut Game<'_>| {
            game.lan_guest_packet(
                12,
                S::UseItemOn(play::UseItemOn {
                    hand: 0,
                    pos: [4, 64, 6],
                    face: 4,
                    cursor: [0.5, 0.5, 0.5],
                    inside: false,
                    world_border: false,
                    sequence: 1,
                }),
            );
        };
        probe.cancels(true);
        use_frame(game);
        assert_eq!(probe.take().len(), 1, "the mod heard the placement");
        assert_eq!(game.item_frames.iter().count(), 0, "a cancelled frame is not hung");
        assert_eq!(game.command_guest(12).unwrap().name, name);
        probe.cancels(false);
        use_frame(game);
        assert_eq!(probe.take().len(), 1);
        assert_eq!(game.item_frames.iter().count(), 1, "the uncancelled frame hangs");
    });
}
