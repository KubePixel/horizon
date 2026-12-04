#![cfg(test)]
//! Behaviour tests for the entity and living-entity hooks that had none (the package
//! `docs/design/mod-api/test-packages/entities.md`): a test mod listens through the real route,
//! the engine runs its own code path, and each test asserts what the engine did with the answer.
use super::Game;
use crate::game::native_entity_refs::tests::with_game;
use horizon_client::{items::ItemStack, motion::PlayerMotion};
use horizon_core::geometry::Vec3;
use mod_api::{Flow, Hooks, ServerHost};
use std::sync::{Arc, Mutex};

/// Runs `test` in a game whose only mod is `hooks`.
fn with_probe(hooks: impl Hooks + 'static, test: impl FnOnce(&mut Game<'_>)) {
    let mods: mod_api::Mods = vec![mod_api::ModEntry::new("coverage", Box::new(hooks))].into();
    mod_platform::testing::with_mods(mods, || with_game(test));
}

/// A creative player at a fixed spot, still, as the bow tests make one.
fn creative_player(game: &mut Game<'_>) {
    game.creative = true;
    game.player = Some(PlayerMotion::new(game.motion, Vec3::new(10.5, 64.0, -3.25)).unwrap());
    game.previous_position = game.player.as_ref().expect("a player").position;
}

// ------------------------------------------------------------------ arrow_loose, entity_shoot_bow

#[derive(Default)]
struct BowLog {
    /// `(has_ammo, charge)` as `arrow_loose` heard it.
    loose: Vec<(bool, i32)>,
    /// The force of each arrow `entity_shoot_bow` reported.
    shots: Vec<f32>,
}
struct BowProbe {
    cancel: bool,
    set_charge: Option<i32>,
    log: Arc<Mutex<BowLog>>,
}
#[mod_api::__subscriptions]
impl Hooks for BowProbe {
    fn arrow_loose(
        &self,
        _: &mut dyn ServerHost,
        event: &mut mod_api::ArrowLooseEvent<'_>,
    ) -> Flow {
        self.log
            .lock()
            .unwrap()
            .loose
            .push((event.has_ammo, event.charge));
        if let Some(charge) = self.set_charge {
            event.charge = charge;
        }
        if self.cancel {
            Flow::Cancel
        } else {
            Flow::Continue
        }
    }
    fn entity_shoot_bow(
        &self,
        _: &mut dyn ServerHost,
        event: &mut mod_api::EntityShootBowEvent<'_>,
    ) {
        self.log.lock().unwrap().shots.push(event.force);
    }
}

/// Releases a bow drawn for `ticks` with the probe listening; the arrows that left and what the
/// hooks heard.
fn release(cancel: bool, set_charge: Option<i32>, ticks: u32) -> (usize, BowLog) {
    let log = Arc::new(Mutex::new(BowLog::default()));
    let probe = BowProbe {
        cancel,
        set_charge,
        log: log.clone(),
    };
    let mut arrows = 0;
    with_probe(probe, |game| {
        creative_player(game);
        let bow = ItemStack::new("minecraft:bow", 1);
        *game.held_mut() = Some(bow.clone());
        let before = game.creatures.projectiles.len();
        game.release_bow(&bow, ticks);
        arrows = game.creatures.projectiles.len() - before;
    });
    let log = std::mem::take(&mut *log.lock().unwrap());
    (arrows, log)
}

/// `ArrowLooseEvent`: a listener that cancels, or zeroes the charge, keeps the arrow in the quiver
/// (no projectile, no `entity_shoot_bow`); one that raises the charge of a short draw gets a full
/// shot; a plain listener changes nothing, and `entity_shoot_bow` reports the shot's force.
#[test]
#[ignore = "daily"]
fn arrow_loose_decides_whether_the_bow_shoots_and_how_hard() {
    crate::game::in_own_process(
        "game::neoforge_coverage_entities_tests::arrow_loose_decides_whether_the_bow_shoots_and_how_hard",
        || {
            // A full draw, heard and left alone: one arrow at a power of 3 (power 1 * 3).
            let (arrows, log) = release(false, None, 20);
            assert_eq!(arrows, 1);
            assert_eq!(log.loose, [(true, 20)]);
            assert_eq!(log.shots, [3.0]);
            // Cancelled: nothing leaves the bow.
            let (arrows, log) = release(true, None, 20);
            assert_eq!(arrows, 0);
            assert_eq!(log.loose, [(true, 20)]);
            assert!(log.shots.is_empty());
            // A charge of nothing is under vanilla's minimum power: no shot either.
            let (arrows, log) = release(false, Some(0), 20);
            assert_eq!((arrows, log.shots.len()), (0, 0));
            // A two-tick draw is too weak for vanilla; the listener makes it a full one.
            let (arrows, log) = release(false, None, 2);
            assert_eq!((arrows, log.shots.len()), (0, 0));
            let (arrows, log) = release(false, Some(20), 2);
            assert_eq!((arrows, log.shots), (1, vec![3.0]));
        },
    );
}

// ------------------------------------------------------------------ spawn_change

struct SpawnProbe(Arc<Mutex<Vec<([i32; 3], [f32; 2])>>>);
#[mod_api::__subscriptions]
impl Hooks for SpawnProbe {
    fn spawn_change(&self, _: &mut dyn ServerHost, event: &mut mod_api::SpawnChangeEvent) {
        self.0.lock().unwrap().push((event.pos, event.angle));
    }
}

/// The world's spawn moves (the `setworldspawn` command's route): the level records it and a
/// listener hears the new point, with the yaw wrapped as the engine stores it.
#[test]
#[ignore = "daily"]
fn moving_the_world_spawn_tells_a_listener_the_new_point_and_angle() {
    let heard = Arc::new(Mutex::new(Vec::new()));
    let mut stored = None;
    with_probe(SpawnProbe(heard.clone()), |game| {
        game.set_world_spawn([12, 70, -4], [370.0, 95.0]);
        stored = Some((game.level.world_spawn, game.level.world_spawn_angle));
    });
    assert_eq!(stored, Some((Some([12, 70, -4]), [10.0, 90.0])));
    // Pitch is clamped to 90 and yaw wrapped to (-180, 180] before the hook.
    assert_eq!(*heard.lock().unwrap(), [([12, 70, -4], [10.0, 90.0])]);
}

// ------------------------------------------------------------------ create_spawn_position

#[derive(Default)]
struct CreateProbe {
    cancel: bool,
    heard: Arc<Mutex<Vec<([i32; 3], [f32; 2])>>>,
}
#[mod_api::__subscriptions]
impl Hooks for CreateProbe {
    fn create_spawn_position(
        &self,
        _: &mut dyn ServerHost,
        event: &mut mod_api::CreateSpawnPositionEvent<'_>,
    ) -> Flow {
        self.heard
            .lock()
            .unwrap()
            .push((*event.position, *event.rotation));
        if self.cancel {
            *event.position = [100, 80, -40];
            *event.rotation = [45.0, 0.0];
            return Flow::Cancel;
        }
        Flow::Continue
    }
}

/// `LevelEvent.CreateSpawnPosition`, cancelled: the level's spawn is the point the mod set and
/// vanilla's spiral search does not run.
#[test]
#[ignore = "daily"]
fn a_cancelled_create_spawn_position_sets_the_world_spawn_to_the_mods_point() {
    let heard = Arc::new(Mutex::new(Vec::new()));
    let probe = CreateProbe {
        cancel: true,
        heard: heard.clone(),
    };
    let mut result = None;
    with_probe(probe, |game| {
        let found = game.find_world_spawn().unwrap();
        result = Some((found, game.level.world_spawn, game.level.world_spawn_angle));
    });
    assert_eq!(
        result,
        Some((Some([100, 80, -40]), Some([100, 80, -40]), [45.0, 0.0]))
    );
    assert_eq!(heard.lock().unwrap().len(), 1);
}

// ------------------------------------------------------------------ mob_effect_remove

struct RemoveProbe {
    cancel: bool,
    amplifiers: Arc<Mutex<Vec<i32>>>,
}
#[mod_api::__subscriptions]
impl Hooks for RemoveProbe {
    fn mob_effect_remove(
        &self,
        _: &mut dyn ServerHost,
        event: &mut mod_api::MobEffectRemoveEvent,
    ) -> Flow {
        self.amplifiers.lock().unwrap().push(event.amplifier);
        if self.cancel {
            Flow::Cancel
        } else {
            Flow::Continue
        }
    }
}

/// `MobEffectEvent.Remove`: a mod cancelling keeps the player's effect when the game clears it;
/// without a cancel the effect goes.
#[test]
#[ignore = "daily"]
fn a_mod_can_keep_an_effect_the_game_removes() {
    crate::game::in_own_process(
        "game::neoforge_coverage_entities_tests::a_mod_can_keep_an_effect_the_game_removes",
        || {
            for cancel in [true, false] {
                let amplifiers = Arc::new(Mutex::new(Vec::new()));
                let probe = RemoveProbe {
                    cancel,
                    amplifiers: amplifiers.clone(),
                };
                let mut left = 0;
                with_probe(probe, |game| {
                    creative_player(game);
                    game.add_player_effect(horizon_client::effects::EffectInstance::new(
                        "speed", 600, 1,
                    ));
                    assert_eq!(game.potions.effects.list.len(), 1);
                    game.remove_player_effects(None);
                    left = game.potions.effects.list.len();
                });
                assert_eq!(left, usize::from(cancel), "cancel {cancel}");
                assert_eq!(*amplifiers.lock().unwrap(), [1]);
            }
        },
    );
}

// ------------------------------------------------------------------ on_equip

struct EquipProbe(Arc<Mutex<Vec<(String, Option<String>)>>>);
#[mod_api::__subscriptions]
impl Hooks for EquipProbe {
    fn on_equip(&self, _: &mut dyn ServerHost, event: &mut mod_api::OnEquipEvent<'_>) {
        let new = event.new.map(|stack| format!("{}", mod_api::__private::item_key_id(stack.item()).unwrap()));
        self.0.lock().unwrap().push((event.slot.to_string(), new));
    }
}

/// `LivingEntity.onEquipItem`: a player who puts on a helmet is heard with slot and item, and the
/// engine plays the equip sound of the new item; swapping in an identical stack is no change.
#[test]
#[ignore = "daily"]
fn a_player_equipping_armour_is_heard_with_slot_and_item() {
    let heard = Arc::new(Mutex::new(Vec::new()));
    let mut sounds = Vec::new();
    with_probe(EquipProbe(heard.clone()), |game| {
        creative_player(game);
        game.audio.capture = Some(Vec::new());
        let helmet = ItemStack::new("minecraft:iron_helmet", 1);
        game.player_on_equip("head", None, Some(&helmet));
        game.player_on_equip("head", Some(&helmet), Some(&helmet));
        sounds = game
            .audio
            .capture
            .take()
            .unwrap()
            .into_iter()
            .map(|s| s.event)
            .collect();
    });
    assert_eq!(
        *heard.lock().unwrap(),
        [("head".to_string(), Some("minecraft:iron_helmet".to_string()))]
    );
    assert_eq!(sounds, ["minecraft:item.armor.equip_iron"]);
}

// ------------------------------------------------------------------ mob_effect_added, on_effect_added

#[derive(Default)]
struct EffectLog {
    /// `"on"` for `on_effect_added`, `"added"` for `mob_effect_added`, with the amplifier.
    order: Vec<(&'static str, i32)>,
}
struct AddedProbe(Arc<Mutex<EffectLog>>);
#[mod_api::__subscriptions]
impl Hooks for AddedProbe {
    fn on_effect_added(&self, _: &mut dyn ServerHost, event: &mut mod_api::OnEffectAddedEvent) {
        self.0.lock().unwrap().order.push(("on", event.amplifier));
    }
    fn mob_effect_added(&self, _: &mut dyn ServerHost, event: &mut mod_api::MobEffectAddedEvent) {
        self.0.lock().unwrap().order.push(("added", event.amplifier));
    }
}

/// A content mod's effect given to the player: the first time `on_effect_added` then
/// `mob_effect_added` hear it; a second add of the same effect (a refresh at another strength) is
/// heard by `mob_effect_added` alone.
#[test]
#[ignore = "daily"]
fn a_content_effect_is_announced_as_added_and_as_started() {
    crate::game::in_own_process(
        "game::neoforge_coverage_entities_tests::a_content_effect_is_announced_as_added_and_as_started",
        || {
            use horizon_client::{brewing, effects::EffectInstance};
            assert!(brewing::register_mod_effects_owned([(
                "coverage".into(),
                "test:effect".into(),
                0,
                brewing::Category::Neutral,
                None,
            )]));
            let log = Arc::new(Mutex::new(EffectLog::default()));
            with_probe(AddedProbe(log.clone()), |game| {
                creative_player(game);
                let id = brewing::effect("test:effect").unwrap().id;
                game.add_player_effect(EffectInstance::new(id, 600, 0));
                game.add_player_effect(EffectInstance::new(id, 600, 2));
            });
            assert_eq!(
                log.lock().unwrap().order,
                [("on", 0), ("added", 0), ("added", 2)]
            );
        },
    );
}

// ------------------------------------------------------------------ item_despawn

struct DespawnProbe(Arc<Mutex<Vec<(String, i32)>>>);
#[mod_api::__subscriptions]
impl Hooks for DespawnProbe {
    fn item_despawn(&self, _: &mut dyn ServerHost, event: &mut mod_api::ItemDespawnEvent<'_>) {
        self.0
            .lock()
            .unwrap()
            .push((event.item.to_string(), event.count));
    }
}

/// An item entity at the end of its lifetime goes (the engine removes it) and a listener hears
/// what was lost; a young one is neither removed nor reported.
#[test]
#[ignore = "daily"]
fn an_item_reaching_its_lifetime_is_removed_and_reported() {
    let heard = Arc::new(Mutex::new(Vec::new()));
    let mut left = (usize::MAX, usize::MAX);
    with_probe(DespawnProbe(heard.clone()), |game| {
        creative_player(game);
        game.options.dedicated = Some(Vec::new());
        for x in -2..=2 {
            for z in -2..=2 {
                game.world
                    .chunks
                    .insert((x, z), Arc::new(horizon_client::chunk::Chunk::empty(x, z)));
            }
        }
        game.update_chunk_tickets();
        game.spawn_item(
            ItemStack::new("minecraft:stone", 3),
            [10.5, 70.0, 10.5],
            [0.0; 3],
            0,
        );
        game.spawn_item(
            ItemStack::new("minecraft:dirt", 1),
            [12.5, 70.0, 10.5],
            [0.0; 3],
            0,
        );
        game.dropped.update(0, |item| item.age = item.lifespan);
        game.ticked_entities_through = u32::MAX;
        game.tick_items();
        left = (
            game.dropped.len(),
            game.dropped
                .iter()
                .filter(|d| &*d.stack.item == "minecraft:dirt")
                .count(),
        );
    });
    assert_eq!(left, (1, 1), "only the old item went");
    assert_eq!(*heard.lock().unwrap(), [("minecraft:stone".to_string(), 3)]);
}
