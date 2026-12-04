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
        let new = event
            .new
            .map(|stack| mod_api::__private::item_key_id(stack.item()).unwrap().to_string());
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
        [(
            "head".to_string(),
            Some("minecraft:iron_helmet".to_string())
        )]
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
        self.0
            .lock()
            .unwrap()
            .order
            .push(("added", event.amplifier));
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

// ------------------------------------------------------------------ build_creative_mode_tab_contents

struct TabProbe;
#[mod_api::__subscriptions]
impl Hooks for TabProbe {
    fn build_creative_mode_tab_contents(
        &self,
        _: &mut dyn mod_api::ClientHost,
        event: &mut mod_api::BuildCreativeModeTabContentsEvent<'_>,
    ) {
        if event.tab == "minecraft:ingredients" {
            event.items.push(
                mod_api::ItemStack::new(
                    mod_api::__private::item_key("minecraft:diamond_pickaxe").unwrap(),
                    1,
                )
                .unwrap(),
            );
        }
    }
}

/// A mod's stack for the ingredients tab shows up in that tab (and only there, beside the
/// pickaxe's own tools tab) once the creative screen builds its tabs.
#[test]
#[ignore = "daily"]
fn a_mod_adds_a_stack_to_a_creative_tab() {
    let mut tabs = Vec::new();
    with_probe(TabProbe, |game| {
        game.refresh_creative_tabs();
        let pickaxe = ItemStack::new("minecraft:diamond_pickaxe", 1);
        let headers = game.creative_screen.tab_headers();
        tabs = game
            .creative_screen
            .tabs_containing(&pickaxe)
            .into_iter()
            .map(|i| headers[i].id.clone())
            .collect();
    });
    assert!(
        tabs.contains(&"minecraft:ingredients".to_string()),
        "{tabs:?}"
    );
    assert!(
        tabs.contains(&"minecraft:tools_and_utilities".to_string()),
        "{tabs:?}"
    );
}

// ------------------------------------------------------------------ anvil_damaged

struct AnvilProbe(Arc<Mutex<Vec<(String, String)>>>);
#[mod_api::__subscriptions]
impl Hooks for AnvilProbe {
    fn anvil_damaged(&self, _: &mut dyn ServerHost, event: &mut mod_api::AnvilDamagedEvent<'_>) {
        self.0
            .lock()
            .unwrap()
            .push((event.from.to_string(), event.to.to_string()));
    }
}

/// Using an anvil outside creative sometimes wears it (12%): the block changes to the next stage
/// and a listener hears the stage it left and the one it took.
#[test]
#[ignore = "daily"]
fn a_worn_anvil_is_reported_with_both_stages() {
    let heard = Arc::new(Mutex::new(Vec::new()));
    let mut block = String::new();
    with_probe(AnvilProbe(heard.clone()), |game| {
        game.world
            .chunks
            .insert((0, 0), Arc::new(horizon_client::chunk::Chunk::empty(0, 0)));
        let anvil = game
            .pack
            .assets
            .registry
            .default_state("minecraft:anvil")
            .unwrap();
        game.world.set(5, 64, 5, anvil).unwrap();
        for _ in 0..500 {
            if game.anvil_used([5, 64, 5], false) || heard.lock().unwrap().len() == 1 {
                break;
            }
        }
        block = game
            .res
            .facts()
            .get(game.world.block(5, 64, 5))
            .name
            .to_string();
    });
    assert_eq!(block, "minecraft:chipped_anvil");
    assert_eq!(
        *heard.lock().unwrap(),
        [(
            "minecraft:anvil".to_string(),
            "minecraft:chipped_anvil".to_string()
        )]
    );
}

// ------------------------------------------------------------------ get_equipment_drop_chance

struct DropChanceProbe {
    set: Option<f32>,
    /// `(original_chance, preserved)` for the main hand, as the hook heard them.
    heard: Arc<Mutex<Vec<(f32, bool)>>>,
}
#[mod_api::__subscriptions]
impl Hooks for DropChanceProbe {
    fn get_equipment_drop_chance(
        &self,
        _: &mut dyn ServerHost,
        event: &mut mod_api::GetEquipmentDropChanceEvent<'_>,
    ) {
        if event.slot == mod_api::EquipmentSlot::MainHand {
            self.heard
                .lock()
                .unwrap()
                .push((event.original_chance, event.preserved));
            if let Some(chance) = self.set {
                event.chance = chance;
            }
        }
    }
}

/// A zombie holding an iron sword dies by `command`; `own_chance` is the sword's own drop chance
/// (`None`: the default 8.5%) and `set` what a mod makes of it. The swords on the ground and
/// what the hook heard.
fn sword_after(
    command: &str,
    own_chance: Option<f32>,
    set: Option<f32>,
) -> (usize, Vec<(f32, bool)>) {
    let heard = Arc::new(Mutex::new(Vec::new()));
    let mut swords = 0;
    with_probe(
        DropChanceProbe {
            set,
            heard: heard.clone(),
        },
        |game| {
            game.build_registries();
            game.load_server_loot();
            game.set_allow_commands(true);
            game.world
                .chunks
                .insert((0, 0), Arc::new(horizon_client::chunk::Chunk::empty(0, 0)));
            game.block_ticks
                .add_empty_chunk(horizon_core::position::ChunkPos::new(0, 0))
                .unwrap();
            push_mob(game, 120, "minecraft:zombie", [8.5, 100.0, 8.5]);
            let i = game.mobs.len() - 1;
            game.mobs[i]
                .extra
                .set_main_hand(Some(Arc::from("minecraft:iron_sword")));
            if let Some(chance) = own_chance {
                game.mobs[i].extra.drop_chances = Some(Box::new([chance; 8]));
            }
            assert!(game.run_command(command));
            game.tick_creature_entities().unwrap();
            swords = game
                .dropped
                .iter()
                .filter(|d| &*d.stack.item == "minecraft:iron_sword")
                .count();
        },
    );
    let heard = std::mem::take(&mut *heard.lock().unwrap());
    (swords, heard)
}

/// `Mob.dropCustomDeathLoot`: a sword with a drop chance above 1 is preserved and drops on any
/// death, `/kill` included (its generic_kill hit is a source like any other); the hook is asked
/// first and its chance wins, so a mod setting 0 keeps even a preserved sword. A sword with the
/// default chance drops only after a player kill, whatever chance a mod gives it (no player
/// here).
#[test]
#[ignore = "daily"]
fn a_mod_sets_the_chance_a_dying_mob_drops_its_held_item() {
    crate::game::in_own_process(
        "game::neoforge_coverage_entities_tests::a_mod_sets_the_chance_a_dying_mob_drops_its_held_item",
        || {
            // Preserved by its own chance 2.0: dropped by /kill, the hook told so.
            assert_eq!(
                sword_after("kill @e[type=zombie]", Some(2.0), None),
                (1, vec![(2.0, true)])
            );
            // The mod's chance replaces it: 0 keeps the sword, 2 still drops it.
            assert_eq!(
                sword_after("kill @e[type=zombie]", Some(2.0), Some(0.0)).0,
                0
            );
            assert_eq!(
                sword_after("kill @e[type=zombie]", Some(2.0), Some(2.0)).0,
                1
            );
            // Not preserved and not killed by a player: a mod's 1.0 does not make it drop.
            let (swords, heard) = sword_after(
                "damage @e[type=zombie,limit=1] 100 minecraft:magic",
                None,
                Some(1.0),
            );
            assert_eq!(swords, 0);
            assert_eq!(heard, vec![(0.085, false)]);
        },
    );
}

// ------------------------------------------------------------------ living_get_projectile

struct ProjectileProbe(Option<&'static str>);
#[mod_api::__subscriptions]
impl Hooks for ProjectileProbe {
    fn living_get_projectile(
        &self,
        _: mod_api::HostSide<'_>,
        event: &mut mod_api::LivingGetProjectileEvent<'_>,
    ) {
        *event.projectile = self.0.map(|item| {
            mod_api::ItemStack::new(mod_api::__private::item_key(item).unwrap(), 1).unwrap()
        });
    }
}

/// A mod replacing a player's projectile: the bow draws the replacement (and leaves the quiver's
/// arrows alone), and a mod that answers none leaves the bow with no ammunition at all.
#[test]
#[ignore = "daily"]
fn a_mod_replaces_or_removes_the_ammunition_a_player_draws() {
    crate::game::in_own_process(
        "game::neoforge_coverage_entities_tests::a_mod_replaces_or_removes_the_ammunition_a_player_draws",
        || {
            for (answer, expect) in [
                (
                    Some("minecraft:spectral_arrow"),
                    Some(("minecraft:spectral_arrow", None)),
                ),
                (None, None),
            ] {
                let mut drawn = None;
                let mut arrows = 0;
                with_probe(ProjectileProbe(answer), |game| {
                    creative_player(game);
                    game.creative = false;
                    game.inventory[9] = Some(ItemStack::new("minecraft:arrow", 4));
                    let bow = ItemStack::new("minecraft:bow", 1);
                    *game.held_mut() = Some(bow.clone());
                    drawn = game
                        .get_projectile(&bow)
                        .map(|ammo| (ammo.stack.item.to_string(), ammo.slot));
                    let before = game.creatures.projectiles.len();
                    game.release_bow(&bow, 20);
                    arrows = game.creatures.projectiles.len() - before;
                    assert_eq!(game.inventory[9].as_ref().map(|s| s.count), Some(4));
                });
                assert_eq!(
                    drawn,
                    expect.map(|(item, slot): (&str, Option<usize>)| (item.to_string(), slot))
                );
                assert_eq!(arrows, usize::from(answer.is_some()));
            }
        },
    );
}

// ------------------------------------------------------------------ block_dispense_armor

struct ArmorProbe(Arc<Mutex<Vec<(String, String)>>>);
#[mod_api::__subscriptions]
impl Hooks for ArmorProbe {
    fn block_dispense_armor(
        &self,
        _: &mut dyn ServerHost,
        event: &mut mod_api::BlockDispenseArmorEvent<'_>,
    ) {
        self.0
            .lock()
            .unwrap()
            .push((event.item.to_string(), event.target.to_string()));
    }
}

/// A dispenser facing an armor stand puts a helmet on it: one helmet leaves the stack, the stand
/// wears it, and a listener hears the item and the kind of target.
#[test]
#[ignore = "daily"]
fn a_dispenser_dressing_an_armor_stand_is_reported() {
    let heard = Arc::new(Mutex::new(Vec::new()));
    let mut result = None;
    with_probe(ArmorProbe(heard.clone()), |game| {
        game.options.dedicated = Some(Vec::new());
        game.world
            .chunks
            .insert((0, 0), Arc::new(horizon_client::chunk::Chunk::empty(0, 0)));
        game.armor_stands
            .push(horizon_client::entities::ArmorStand::new(
                1,
                Vec3::new(6.5, 64.0, 5.5),
                0.0,
            ));
        let left = game
            .dispense_item(
                (5, 64, 5),
                horizon_core::geometry::Direction::East,
                ItemStack::new("minecraft:iron_helmet", 3),
            )
            .unwrap();
        result = Some((
            left.map(|s| s.count),
            game.armor_stands[0].equipment.iter().flatten().count(),
        ));
    });
    assert_eq!(result, Some((Some(2), 1)));
    assert_eq!(
        *heard.lock().unwrap(),
        [(
            "minecraft:iron_helmet".to_string(),
            "armor_stand".to_string()
        )]
    );
}

// ------------------------------------------------------------------ entity_shoot_bow (crossbow)

/// A crossbow volley reports each arrow with the crossbow's power (3.15).
#[test]
#[ignore = "daily"]
fn a_crossbow_shot_is_reported_with_its_power() {
    let log = Arc::new(Mutex::new(BowLog::default()));
    let probe = BowProbe {
        cancel: false,
        set_charge: None,
        log: log.clone(),
    };
    let mut arrows = 0;
    with_probe(probe, |game| {
        creative_player(game);
        let mut crossbow = ItemStack::new("minecraft:crossbow", 1);
        crossbow.data_mut().charged = vec![ItemStack::new("minecraft:arrow", 1); 2];
        *game.held_mut() = Some(crossbow);
        let before = game.creatures.projectiles.len();
        game.shoot_crossbow();
        arrows = game.creatures.projectiles.len() - before;
    });
    assert_eq!(arrows, 2);
    assert_eq!(log.lock().unwrap().shots, [3.15, 3.15]);
}

// ------------------------------------------------------------------ entity_enter_block

struct EnterProbe(Arc<Mutex<Vec<(u32, String, [i32; 3], String)>>>);
#[mod_api::__subscriptions]
impl Hooks for EnterProbe {
    fn entity_enter_block(
        &self,
        _: &mut dyn ServerHost,
        event: &mut mod_api::EntityEnterBlockEvent<'_>,
    ) {
        self.0.lock().unwrap().push((
            event.entity,
            event.kind.to_string(),
            event.pos,
            event.block.to_string(),
        ));
    }
}

/// A bee that goes into a hive is stored there and gone from the level, and a listener hears the
/// bee, the position and the block it entered; a full hive refuses it and nothing is reported.
#[test]
#[ignore = "daily"]
fn a_bee_entering_a_hive_is_reported_once_stored() {
    use horizon_client::{containers::BlockEntity, mobs::Mob};
    let heard = Arc::new(Mutex::new(Vec::new()));
    let mut result = None;
    with_probe(EnterProbe(heard.clone()), |game| {
        game.world
            .chunks
            .insert((0, 0), Arc::new(horizon_client::chunk::Chunk::empty(0, 0)));
        let hive = game
            .pack
            .assets
            .registry
            .default_state("minecraft:beehive")
            .unwrap();
        game.world.set(8, 64, 8, hive).unwrap();
        game.world.block_entities.insert(
            (8, 64, 8),
            BlockEntity::Beehive(Box::default()),
        );
        let kind = game.res.mob_types().get("minecraft:bee").unwrap().clone();
        game.mobs
            .push(Mob::new(42, kind, Vec3::new(8.0, 64.0, 8.0), 0.0));
        game.bee_enter_hive(42, [8, 64, 8]);
        let Some(BlockEntity::Beehive(h)) = game.world.block_entities.get(&(8, 64, 8)) else {
            panic!("no hive");
        };
        result = Some((
            h.bees.len(),
            game.mobs.iter().any(|m| m.id == 42 && !m.removed),
        ));
    });
    assert_eq!(result, Some((1, false)));
    assert_eq!(
        *heard.lock().unwrap(),
        [(
            42,
            "minecraft:bee".to_string(),
            [8, 64, 8],
            "minecraft:beehive".to_string()
        )]
    );
}

// ------------------------------------------------------------------ block_shear_entity

struct ShearProbe(Arc<Mutex<Vec<(u32, String)>>>);
#[mod_api::__subscriptions]
impl Hooks for ShearProbe {
    fn block_shear_entity(
        &self,
        _: &mut dyn ServerHost,
        event: &mut mod_api::BlockShearEntityEvent<'_>,
    ) {
        self.0
            .lock()
            .unwrap()
            .push((event.entity, event.kind.to_string()));
    }
}

/// A dispenser's shears take the sheep's wool and the listener hears the sheep; a second try on
/// the same (now sheared) sheep shears nothing and is not reported.
#[test]
#[ignore = "daily"]
fn a_dispenser_shearing_a_sheep_is_reported_once() {
    use horizon_client::mobs::Mob;
    let heard = Arc::new(Mutex::new(Vec::new()));
    let mut result = None;
    with_probe(ShearProbe(heard.clone()), |game| {
        game.options.dedicated = Some(Vec::new());
        game.load_server_loot();
        game.world
            .chunks
            .insert((0, 0), Arc::new(horizon_client::chunk::Chunk::empty(0, 0)));
        let kind = game.res.mob_types().get("minecraft:sheep").unwrap().clone();
        game.mobs
            .push(Mob::new(77, kind, Vec3::new(6.5, 64.0, 5.5), 0.0));
        let first = game.shear_entity((6, 64, 5)).unwrap();
        let wool = game
            .dropped
            .iter()
            .filter(|d| d.stack.item.ends_with("_wool"))
            .map(|d| d.stack.count)
            .sum::<u32>();
        let second = game.shear_entity((6, 64, 5)).unwrap();
        result = Some((first, wool > 0, second));
    });
    assert_eq!(result, Some((true, true, false)));
    assert_eq!(
        *heard.lock().unwrap(),
        [(77, "minecraft:sheep".to_string())]
    );
}

// ------------------------------------------------------------------ entity_drop_item, entity_breed, entity_break_door

#[derive(Default)]
struct MobLog {
    drops: Vec<(u32, String, i32)>,
    breeds: Vec<(u32, u32, Option<u32>)>,
    doors: Vec<(u32, String, [i32; 3])>,
}
struct MobProbe(Arc<Mutex<MobLog>>);
#[mod_api::__subscriptions]
impl Hooks for MobProbe {
    fn entity_drop_item(
        &self,
        _: &mut dyn ServerHost,
        event: &mut mod_api::EntityDropItemEvent<'_>,
    ) {
        self.0
            .lock()
            .unwrap()
            .drops
            .push((event.entity, event.item.to_string(), event.count));
    }
    fn entity_breed(&self, _: &mut dyn ServerHost, event: &mut mod_api::EntityBreedEvent) {
        self.0
            .lock()
            .unwrap()
            .breeds
            .push((event.parent, event.partner, event.child));
    }
    fn entity_break_door(
        &self,
        _: &mut dyn ServerHost,
        event: &mut mod_api::EntityBreakDoorEvent<'_>,
    ) {
        self.0
            .lock()
            .unwrap()
            .doors
            .push((event.entity, event.kind.to_string(), event.pos));
    }
}

fn push_mob(game: &mut Game<'_>, id: u32, kind: &str, at: [f64; 3]) {
    let kind = game.res.mob_types().get(kind).unwrap().clone();
    game.mobs.push(horizon_client::mobs::Mob::new(
        id,
        kind,
        Vec3::new(at[0], at[1], at[2]),
        0.0,
    ));
    game.next_entity = game.next_entity.max(id);
}

/// A mob drops a stack (a fox's berries, a goat's horn): the item entity appears at the mob's
/// drop point, and a listener heard the item and count first.
#[test]
#[ignore = "daily"]
fn a_mobs_dropped_stack_becomes_an_item_and_is_reported() {
    use horizon_client::mobs::MobEvent;
    let log = Arc::new(Mutex::new(MobLog::default()));
    let mut result = None;
    with_probe(MobProbe(log.clone()), |game| {
        game.options.dedicated = Some(Vec::new());
        game.world
            .chunks
            .insert((0, 0), Arc::new(horizon_client::chunk::Chunk::empty(0, 0)));
        push_mob(game, 60, "minecraft:fox", [8.5, 64.0, 8.5]);
        game.handle_mob_events(vec![MobEvent::DropStack {
            mob: 60,
            stack: ItemStack::new("minecraft:sweet_berries", 3),
            at: [8.5, 64.5, 8.5],
        }])
        .unwrap();
        result = Some(
            game.dropped
                .iter()
                .filter(|d| &*d.stack.item == "minecraft:sweet_berries")
                .map(|d| d.stack.count)
                .sum::<u32>(),
        );
    });
    assert_eq!(result, Some(3));
    assert_eq!(
        log.lock().unwrap().drops,
        [(60, "minecraft:sweet_berries".to_string(), 3)]
    );
}

/// Two cows bred: a calf joins the level, and the listener hears the parents and the child's id.
#[test]
#[ignore = "daily"]
fn a_breeding_adds_the_baby_and_reports_its_id() {
    use horizon_client::mobs::{BreedExperience, MobEvent};
    let log = Arc::new(Mutex::new(MobLog::default()));
    let mut cows = (0, 0);
    with_probe(MobProbe(log.clone()), |game| {
        game.options.dedicated = Some(Vec::new());
        game.world
            .chunks
            .insert((0, 0), Arc::new(horizon_client::chunk::Chunk::empty(0, 0)));
        push_mob(game, 61, "minecraft:cow", [8.5, 64.0, 8.5]);
        push_mob(game, 62, "minecraft:cow", [9.5, 64.0, 8.5]);
        let count = |g: &Game<'_>| {
            g.mobs
                .iter()
                .filter(|m| m.species() == horizon_client::mobs::Species::Cow)
                .count()
        };
        cows.0 = count(game);
        game.handle_mob_events(vec![MobEvent::Breed {
            parent: 61,
            partner: 62,
            equine: None,
            parent_variant: None,
            wolf_voice: None,
            experience: BreedExperience::Deferred,
        }])
        .unwrap();
        cows.1 = count(game);
    });
    assert_eq!(cows, (2, 3));
    let log = log.lock().unwrap();
    assert_eq!(log.breeds.len(), 1);
    let (parent, partner, child) = log.breeds[0];
    assert_eq!((parent, partner), (61, 62));
    assert!(child.is_some_and(|id| id != 61 && id != 62));
}

/// A zombie breaking a door: the door block is gone and the listener hears who and where.
#[test]
#[ignore = "daily"]
fn a_mob_breaking_a_door_removes_it_and_is_reported() {
    use horizon_client::mobs::MobEvent;
    let log = Arc::new(Mutex::new(MobLog::default()));
    let mut left = String::new();
    with_probe(MobProbe(log.clone()), |game| {
        game.options.dedicated = Some(Vec::new());
        game.world
            .chunks
            .insert((0, 0), Arc::new(horizon_client::chunk::Chunk::empty(0, 0)));
        let door = game
            .pack
            .assets
            .registry
            .default_state("minecraft:oak_door")
            .unwrap();
        game.world.set(8, 64, 8, door).unwrap();
        push_mob(game, 63, "minecraft:zombie", [8.5, 64.0, 9.5]);
        game.handle_mob_events(vec![MobEvent::BreakDoor {
            mob: 63,
            pos: [8, 64, 8],
        }])
        .unwrap();
        left = game
            .res
            .facts()
            .get(game.world.block(8, 64, 8))
            .name
            .to_string();
    });
    assert_eq!(left, "minecraft:air");
    assert_eq!(
        log.lock().unwrap().doors,
        [(63, "minecraft:zombie".to_string(), [8, 64, 8])]
    );
}

// ------------------------------------------------------------------ living_death_message

struct MessageProbe {
    drop_message: bool,
    heard: Arc<Mutex<Vec<(u32, String)>>>,
}
#[mod_api::__subscriptions]
impl Hooks for MessageProbe {
    fn living_death_message(
        &self,
        _: &mut dyn ServerHost,
        event: &mut mod_api::LivingDeathMessageEvent<'_>,
    ) {
        self.heard
            .lock()
            .unwrap()
            .push((event.entity, event.kind.to_string()));
        if self.drop_message {
            *event.message = None;
        }
    }
}

/// A tamed wolf dies and its owner (the player of this game) is told, unless a mod sets the
/// message to none: the chat then gets nothing.
#[test]
#[ignore = "daily"]
fn a_mod_can_silence_the_death_message_a_pet_sends_its_owner() {
    for (drop_message, told) in [(false, 1usize), (true, 0)] {
        let heard = Arc::new(Mutex::new(Vec::new()));
        let mut chat = usize::MAX;
        with_probe(
            MessageProbe {
                drop_message,
                heard: heard.clone(),
            },
            |game| {
                creative_player(game);
                game.chat_capture = Some(Vec::new());
                let owner = game.acting_player_uuid();
                game.level.player_uuid = Some(owner);
                push_mob(game, 70, "minecraft:wolf", [8.5, 64.0, 8.5]);
                let i = game.mobs.len() - 1;
                game.mobs[i].extra.tame = true;
                game.mobs[i].extra.owner = Some(owner);
                let wolf = game.mobs[i].clone();
                game.tell_owner_pet_died(&wolf, None);
                chat = game.chat_capture.as_ref().unwrap().len();
            },
        );
        assert_eq!(chat, told, "drop_message {drop_message}");
        assert_eq!(*heard.lock().unwrap(), [(70, "minecraft:wolf".to_string())]);
    }
}

// ------------------------------------------------------------------ living_heal, living_heal_cause

#[derive(Clone, Copy)]
enum HealMode {
    Leave,
    Halve,
    Cancel,
}
struct HealProbe {
    mode: HealMode,
    causes: Arc<Mutex<Vec<(String, f32)>>>,
}
#[mod_api::__subscriptions]
impl Hooks for HealProbe {
    fn living_heal(
        &self,
        _: &dyn mod_api::LoopContext,
        event: &mut mod_api::LivingHealEvent,
    ) -> Flow {
        match self.mode {
            HealMode::Leave => Flow::Continue,
            HealMode::Halve => {
                event.amount /= 2.0;
                Flow::Continue
            }
            HealMode::Cancel => Flow::Cancel,
        }
    }
    fn living_heal_cause(
        &self,
        _: &dyn mod_api::LoopContext,
        event: &mut mod_api::LivingHealCauseEvent<'_>,
    ) {
        self.causes
            .lock()
            .unwrap()
            .push((event.cause.to_string(), event.amount));
    }
}

/// An instant-health effect heals the player: a mod halving the amount halves the heal, one
/// cancelling it leaves the health alone and no cause is announced; left alone, the cause
/// is "magic" with the full amount.
#[test]
#[ignore = "daily"]
fn a_mod_changes_or_cancels_a_heal_and_hears_why_it_happened() {
    crate::game::in_own_process(
        "game::neoforge_coverage_entities_tests::a_mod_changes_or_cancels_a_heal_and_hears_why_it_happened",
        heal_cases,
    );
}

fn heal_cases() {
    crate::entry::install_client_hooks();
    for (mode, health, causes) in [
        (HealMode::Leave, 14.0, vec![("magic".to_string(), 4.0)]),
        (HealMode::Halve, 12.0, vec![("magic".to_string(), 2.0)]),
        (HealMode::Cancel, 10.0, vec![]),
    ] {
        let heard = Arc::new(Mutex::new(Vec::new()));
        let mut now = 0.0;
        with_probe(
            HealProbe {
                mode,
                causes: heard.clone(),
            },
            |game| {
                creative_player(game);
                game.player
                    .as_mut()
                    .unwrap()
                    .set_health(10.0, false)
                    .unwrap();
                game.apply_effect_action(horizon_client::effects::EffectAction::Heal(4.0));
                now = game.player.as_ref().unwrap().health.health();
            },
        );
        assert_eq!(now, health);
        assert_eq!(*heard.lock().unwrap(), causes);
    }
}

// ------------------------------------------------------------------ entities_unload

struct UnloadProbe(Arc<Mutex<Vec<([i32; 2], usize)>>>);
#[mod_api::__subscriptions]
impl Hooks for UnloadProbe {
    fn entities_unload(
        &self,
        _: &mut dyn ServerHost,
        event: &mut mod_api::EntitiesUnloadEvent<'_>,
    ) {
        self.0.lock().unwrap().push((event.chunk, event.count));
    }
}

/// A chunk unloading takes its cows with it (saved and gone from the level) and the listener
/// hears the chunk and how many entities left.
#[test]
#[ignore = "daily"]
fn unloading_a_chunk_removes_its_entities_and_reports_the_count() {
    let heard = Arc::new(Mutex::new(Vec::new()));
    let mut left = usize::MAX;
    with_probe(UnloadProbe(heard.clone()), |game| {
        let chunk = Arc::new(horizon_client::chunk::Chunk::empty(0, 0));
        game.world.chunks.insert((0, 0), chunk.clone());
        push_mob(game, 80, "minecraft:cow", [8.5, 64.0, 8.5]);
        push_mob(game, 81, "minecraft:cow", [9.5, 64.0, 8.5]);
        game.unload_entities(&[chunk]);
        left = game.mobs.iter().filter(|m| !m.removed).count();
    });
    assert_eq!(left, 0);
    assert_eq!(*heard.lock().unwrap(), [([0, 0], 2)]);
}

// ------------------------------------------------------------------ arrow_nock

struct NockProbe {
    cancel: bool,
    heard: Arc<Mutex<Vec<(String, bool)>>>,
}
#[mod_api::__subscriptions]
impl Hooks for NockProbe {
    fn arrow_nock(&self, _: &mut dyn ServerHost, event: &mut mod_api::ArrowNockEvent<'_>) -> Flow {
        let item = mod_api::__private::item_key_id(event.bow.item())
            .unwrap()
            .to_string();
        self.heard.lock().unwrap().push((item, event.has_ammo));
        if self.cancel {
            Flow::Cancel
        } else {
            Flow::Continue
        }
    }
}

/// Using a bow nocks it (the player starts drawing); a mod cancelling the nock keeps the bow
/// from being drawn at all, and a survival player with no arrows is told `has_ammo` false.
#[test]
#[ignore = "daily"]
fn a_mod_cancelling_the_nock_keeps_the_bow_from_being_drawn() {
    // (cancel, creative, drawing afterwards, has_ammo heard)
    for (cancel, creative, drawing, has_ammo) in [
        (false, true, true, true),
        (true, true, false, true),
        (false, false, false, false),
    ] {
        let heard = Arc::new(Mutex::new(Vec::new()));
        let mut now = None;
        with_probe(
            NockProbe {
                cancel,
                heard: heard.clone(),
            },
            |game| {
                creative_player(game);
                game.creative = creative;
                *game.held_mut() = Some(ItemStack::new("minecraft:bow", 1));
                game.use_hand(None).unwrap();
                now = Some(game.using.is_some());
            },
        );
        assert_eq!(now, Some(drawing), "cancel {cancel}, creative {creative}");
        assert_eq!(
            *heard.lock().unwrap(),
            [("minecraft:bow".to_string(), has_ammo)]
        );
    }
}

// ------------------------------------------------------------------ animal_tame, entity_tame

struct TameProbe {
    cancel: bool,
    tamed: Arc<Mutex<Vec<(u32, bool)>>>,
}
#[mod_api::__subscriptions]
impl Hooks for TameProbe {
    fn animal_tame(&self, _: &mut dyn ServerHost, _: &mut mod_api::AnimalTameEvent<'_>) -> Flow {
        if self.cancel {
            Flow::Cancel
        } else {
            Flow::Continue
        }
    }
    fn entity_tame(&self, _: &mut dyn ServerHost, event: &mut mod_api::EntityTameEvent<'_>) {
        self.tamed
            .lock()
            .unwrap()
            .push((event.entity, event.owner.is_some()));
    }
}

/// A horse that runs around with a rider is tamed by them: it ends owned and `entity_tame` hears
/// it; a mod cancelling `animal_tame` makes the roll fail, so the horse stays wild and nothing is
/// reported.
#[test]
#[ignore = "daily"]
fn a_mod_cancelling_animal_tame_leaves_the_horse_wild() {
    use horizon_client::mobs::MobEvent;
    for (cancel, tame) in [(false, true), (true, false)] {
        let tamed = Arc::new(Mutex::new(Vec::new()));
        let mut now = None;
        with_probe(
            TameProbe {
                cancel,
                tamed: tamed.clone(),
            },
            |game| {
                creative_player(game);
                push_mob(game, 90, "minecraft:horse", [8.5, 64.0, 8.5]);
                game.mount_event(&MobEvent::Tamed { mob: 90 });
                let horse = game.mobs.iter().find(|m| m.id == 90).unwrap();
                now = Some((horse.extra.tame, horse.extra.owner.is_some()));
            },
        );
        assert_eq!(now, Some((tame, tame)), "cancel {cancel}");
        let expect: Vec<(u32, bool)> = if tame { vec![(90, true)] } else { vec![] };
        assert_eq!(*tamed.lock().unwrap(), expect);
    }
}

// ------------------------------------------------------------------ vehicle_create

struct VehicleProbe(Arc<Mutex<Vec<(String, [f64; 3])>>>);
#[mod_api::__subscriptions]
impl Hooks for VehicleProbe {
    fn vehicle_create(&self, _: &mut dyn ServerHost, event: &mut mod_api::VehicleCreateEvent<'_>) {
        self.0
            .lock()
            .unwrap()
            .push((event.kind.to_string(), event.pos));
    }
}

/// A dispenser facing a rail places a minecart on it: the cart exists in the level, one minecart
/// leaves the stack, and the listener hears the kind and where it was made.
#[test]
#[ignore = "daily"]
fn a_dispenser_placing_a_minecart_is_reported() {
    let heard = Arc::new(Mutex::new(Vec::new()));
    let mut result = None;
    with_probe(VehicleProbe(heard.clone()), |game| {
        game.options.dedicated = Some(Vec::new());
        game.world
            .chunks
            .insert((0, 0), Arc::new(horizon_client::chunk::Chunk::empty(0, 0)));
        let rail = game
            .pack
            .assets
            .registry
            .default_state("minecraft:rail")
            .unwrap();
        game.world.set(6, 64, 5, rail).unwrap();
        let left = game
            .dispense_item(
                (5, 64, 5),
                horizon_core::geometry::Direction::East,
                ItemStack::new("minecraft:minecart", 2),
            )
            .unwrap();
        result = Some((game.carts.len(), left.map(|s| s.count)));
    });
    assert_eq!(result, Some((1, Some(1))));
    let heard = heard.lock().unwrap();
    assert_eq!(heard.len(), 1);
    assert_eq!(heard[0].0, "minecraft:minecart");
    assert!(
        (heard[0].1[0] - 6.5).abs() < 1.2 && (heard[0].1[2] - 5.5).abs() < 1.2,
        "{heard:?}"
    );
}

// ------------------------------------------------------------------ living_drown

#[derive(Clone, Copy)]
enum DrownMode {
    Leave,
    Rewrite,
    Cancel,
    Spare,
}
struct DrownProbe(DrownMode);
#[mod_api::__subscriptions]
impl Hooks for DrownProbe {
    fn living_drown(
        &self,
        _: &dyn mod_api::LoopContext,
        event: &mut mod_api::LivingDrownEvent<'_>,
    ) -> Flow {
        match self.0 {
            DrownMode::Leave => Flow::Continue,
            DrownMode::Rewrite => {
                event.damage_amount = 5.0;
                event.bubble_count = 3;
                Flow::Continue
            }
            DrownMode::Cancel => Flow::Cancel,
            DrownMode::Spare => {
                event.is_drowning = false;
                Flow::Continue
            }
        }
    }
}

/// An entity with no air left, one tick before it drowns: vanilla's answer is 2 damage and 8
/// bubbles; a mod can change both, spare the entity, or cancel the whole drowning.
#[test]
#[ignore = "daily"]
fn a_mod_decides_how_an_entity_with_no_air_drowns() {
    crate::game::in_own_process(
        "game::neoforge_coverage_entities_tests::a_mod_decides_how_an_entity_with_no_air_drowns",
        || {
            crate::entry::install_client_hooks();
            let breath = horizon_client::breathing::Breath {
                can_breathe: false,
                consume: 1,
                refill: 0,
            };
            for (mode, expect) in [
                (DrownMode::Leave, Some((Some(2.0), 8))),
                (DrownMode::Rewrite, Some((Some(5.0), 3))),
                (DrownMode::Cancel, None),
                (DrownMode::Spare, None),
            ] {
                let mut out = None;
                let mut air = -19;
                with_probe(DrownProbe(mode), |game| {
                    out = horizon_client::breathing::drown(
                        &game.loop_context,
                        7,
                        "minecraft:zombie",
                        &mut air,
                        300,
                        breath,
                        true,
                    )
                    .map(|d| (d.damage, d.bubbles));
                });
                assert_eq!(out, expect);
            }
        },
    );
}

// ------------------------------------------------------------------ mob_spawned

struct SpawnedProbe(Arc<Mutex<Vec<(String, String, bool)>>>);
#[mod_api::__subscriptions]
impl Hooks for SpawnedProbe {
    fn mob_spawned(&self, _: &mut dyn ServerHost, event: &mut mod_api::MobSpawnedEvent<'_>) {
        self.0.lock().unwrap().push((
            event.dimension.to_string(),
            event.kind.to_string(),
            event.natural,
        ));
    }
}

/// A `/summon`ed cow joins the overworld and the listener hears it with `natural` false (the
/// world's own spawning is the only natural source).
#[test]
#[ignore = "daily"]
fn a_summoned_mob_is_reported_as_not_natural() {
    let heard = Arc::new(Mutex::new(Vec::new()));
    let mut cows = 0;
    with_probe(SpawnedProbe(heard.clone()), |game| {
        game.build_registries();
        game.set_allow_commands(true);
        game.world
            .chunks
            .insert((0, 0), Arc::new(horizon_client::chunk::Chunk::empty(0, 0)));
        game.block_ticks
            .add_empty_chunk(horizon_core::position::ChunkPos::new(0, 0))
            .unwrap();
        assert!(game.run_command("summon cow 8.5 100 8.5"));
        cows = game
            .mobs
            .iter()
            .filter(|m| m.species() == horizon_client::mobs::Species::Cow)
            .count();
    });
    assert_eq!(cows, 1);
    assert_eq!(
        *heard.lock().unwrap(),
        [(
            "minecraft:overworld".to_string(),
            "minecraft:cow".to_string(),
            false
        )]
    );
}

// ------------------------------------------------------------------ potion_brew_pre, potion_brew_post

struct BrewProbe {
    cancel: bool,
    /// The item of slot 0 as `potion_brew_pre` then `potion_brew_post` saw it.
    seen: Arc<Mutex<Vec<(&'static str, Option<String>)>>>,
}
fn slot_zero(stacks: &[Option<mod_api::ItemStack>; 5]) -> Option<String> {
    stacks[0].as_ref().map(|s| {
        mod_api::__private::item_key_id(s.item())
            .unwrap()
            .to_string()
    })
}
#[mod_api::__subscriptions]
impl Hooks for BrewProbe {
    fn potion_brew_pre(
        &self,
        _: &mut dyn ServerHost,
        event: &mut mod_api::PotionBrewPreEvent<'_>,
    ) -> Flow {
        self.seen
            .lock()
            .unwrap()
            .push(("pre", slot_zero(event.stacks)));
        if self.cancel {
            Flow::Cancel
        } else {
            Flow::Continue
        }
    }
    fn potion_brew_post(
        &self,
        _: &mut dyn ServerHost,
        event: &mut mod_api::PotionBrewPostEvent<'_>,
    ) {
        self.seen
            .lock()
            .unwrap()
            .push(("post", slot_zero(event.stacks)));
    }
}

/// A stand that finishes brewing asks the mods first: cancelling keeps the splash potion as it
/// was (and `potion_brew_post` still sees those slots); otherwise dragon's breath turns it into
/// a lingering potion, and the post hook sees the result.
#[test]
#[ignore = "daily"]
fn a_mod_can_cancel_a_brew_and_hears_the_result() {
    use horizon_client::{brewing::BrewingStand, containers::BlockEntity};
    for (cancel, brewed, seen) in [
        (
            true,
            "minecraft:splash_potion",
            vec![
                ("pre", Some("minecraft:splash_potion".to_string())),
                ("post", Some("minecraft:splash_potion".to_string())),
            ],
        ),
        (
            false,
            "minecraft:lingering_potion",
            vec![
                ("pre", Some("minecraft:splash_potion".to_string())),
                ("post", Some("minecraft:lingering_potion".to_string())),
            ],
        ),
    ] {
        let log = Arc::new(Mutex::new(Vec::new()));
        let mut slot = String::new();
        with_probe(
            BrewProbe {
                cancel,
                seen: log.clone(),
            },
            |game| {
                game.world
                    .chunks
                    .insert((0, 0), Arc::new(horizon_client::chunk::Chunk::empty(0, 0)));
                let pos = (8, 64, 8);
                let state = game
                    .pack
                    .assets
                    .registry
                    .default_state("minecraft:brewing_stand")
                    .unwrap();
                game.world.set(pos.0, pos.1, pos.2, state).unwrap();
                let items = [
                    Some(
                        ItemStack::new("minecraft:splash_potion", 1)
                            .with_potion("minecraft:awkward"),
                    ),
                    None,
                    None,
                    Some(ItemStack::new("minecraft:dragon_breath", 2)),
                    None,
                ];
                game.world.block_entities.insert(
                    pos,
                    BlockEntity::Brewing(Box::new(BrewingStand {
                        items,
                        brew_time: 1,
                        total_brew_time: 400,
                        fuel: 5,
                        total_fuel: 20,
                        speed: 1.0,
                        ingredient: None,
                        last_bottles: Some([true, false, false]),
                    })),
                );
                game.tick_brewing_stand(pos).unwrap();
                let Some(BlockEntity::Brewing(b)) = game.world.block_entities.get(&pos) else {
                    panic!("no stand");
                };
                slot = b.items[0].as_ref().unwrap().item.to_string();
            },
        );
        assert_eq!(slot, brewed, "cancel {cancel}");
        assert_eq!(*log.lock().unwrap(), seen, "cancel {cancel}");
    }
}

// ------------------------------------------------------------------ entity_damaged_detail

struct DamagedProbe(Arc<Mutex<Vec<(u32, String, String, u32)>>>);
#[mod_api::__subscriptions]
impl Hooks for DamagedProbe {
    fn entity_damaged_detail(
        &self,
        _: &mut dyn ServerHost,
        event: &mut mod_api::EntityDamagedDetailEvent<'_>,
    ) {
        self.0.lock().unwrap().push((
            event.entity,
            event.kind.to_string(),
            event.damage_type.to_string(),
            event.causing,
        ));
    }
}

/// An armor stand broken by fire: the listener hears the damage type, then the stand is gone and
/// the helmet it wore is on the ground.
#[test]
#[ignore = "daily"]
fn a_stand_burnt_out_is_reported_with_its_damage_type_and_drops_its_equipment() {
    let heard = Arc::new(Mutex::new(Vec::new()));
    let mut result = None;
    with_probe(DamagedProbe(heard.clone()), |game| {
        game.options.dedicated = Some(Vec::new());
        game.world
            .chunks
            .insert((0, 0), Arc::new(horizon_client::chunk::Chunk::empty(0, 0)));
        let mut stand =
            horizon_client::entities::ArmorStand::new(5, Vec3::new(8.5, 64.0, 8.5), 0.0);
        stand.equipment[5] = Some(ItemStack::new("minecraft:iron_helmet", 1));
        game.armor_stands.push(stand);
        game.break_armor_stand_by_anything(0, "minecraft:in_fire", 0);
        result = Some((
            game.armor_stands.len(),
            game.dropped
                .iter()
                .any(|d| &*d.stack.item == "minecraft:iron_helmet"),
        ));
    });
    assert_eq!(result, Some((0, true)));
    assert_eq!(
        *heard.lock().unwrap(),
        [(
            5,
            "minecraft:armor_stand".to_string(),
            "minecraft:in_fire".to_string(),
            0
        )]
    );
}

// ------------------------------------------------------------------ mob_effect_added_detail

type DetailRow = (String, Option<i32>, i32, i32, bool, String);
struct DetailProbe(Arc<Mutex<Vec<DetailRow>>>);
#[mod_api::__subscriptions]
impl Hooks for DetailProbe {
    fn mob_effect_added_detail(
        &self,
        _: &mut dyn ServerHost,
        event: &mut mod_api::MobEffectAddedDetailEvent<'_>,
    ) {
        self.0.lock().unwrap().push((
            event.effect.to_string(),
            event.entity,
            event.amplifier,
            event.duration,
            event.new,
            event.cause.to_string(),
        ));
    }
}

/// Speed II given to the player by a potion: the listener hears the namespaced effect, strength,
/// duration, the cause, and `new` true; giving it again is heard with `new` false, and the
/// player really has the effect at the new strength.
#[test]
#[ignore = "daily"]
fn an_effect_given_to_the_player_is_reported_with_its_cause_and_newness() {
    let heard = Arc::new(Mutex::new(Vec::new()));
    let mut level = None;
    with_probe(DetailProbe(heard.clone()), |game| {
        creative_player(game);
        use horizon_client::effects::EffectInstance;
        game.add_player_effect_by(EffectInstance::new("speed", 600, 1), "potion");
        game.add_player_effect_by(EffectInstance::new("speed", 1200, 2), "command");
        level = game
            .potions
            .effects
            .get("speed")
            .map(|e| (e.amplifier, e.duration));
    });
    assert_eq!(level, Some((2, 1200)));
    let speed = "minecraft:speed".to_string();
    assert_eq!(
        *heard.lock().unwrap(),
        [
            (speed.clone(), None, 1, 600, true, "potion".to_string()),
            (speed, None, 2, 1200, false, "command".to_string()),
        ]
    );
}

// ------------------------------------------------------------------ trade_with_villager

struct TradeProbe(Arc<Mutex<Vec<(u32, String, String, i32)>>>);
#[mod_api::__subscriptions]
impl Hooks for TradeProbe {
    fn trade_with_villager(
        &self,
        _: &mut dyn ServerHost,
        event: &mut mod_api::TradeWithVillagerEvent<'_>,
    ) {
        let result = mod_api::__private::item_key_id(event.offer.result.item())
            .unwrap()
            .to_string();
        self.0.lock().unwrap().push((
            event.merchant,
            event.kind.to_string(),
            result,
            event.offer.uses,
        ));
    }
}

/// A server player's trade with a villager: the listener hears the villager, its type and the
/// live offer (what the player got, the uses already counted); a trade with nobody acting (no
/// server player) is not reported.
#[test]
#[ignore = "daily"]
fn a_trade_with_a_villager_is_reported_with_the_live_offer() {
    use horizon_client::merchant::{ItemCost, MerchantOffer};
    let heard = Arc::new(Mutex::new(Vec::new()));
    let mut uses = (0, 0);
    with_probe(TradeProbe(heard.clone()), |game| {
        creative_player(game);
        game.world
            .chunks
            .insert((0, 0), Arc::new(horizon_client::chunk::Chunk::empty(0, 0)));
        push_mob(game, 95, "minecraft:villager", [8.5, 64.0, 8.5]);
        let offer = || MerchantOffer {
            base_cost_a: ItemCost {
                stack: ItemStack::new("minecraft:emerald", 1),
            },
            cost_b: None,
            result: ItemStack::new("minecraft:bread", 6),
            uses: 1,
            max_uses: 12,
            reward_exp: true,
            special_price_diff: 0,
            demand: 0,
            price_multiplier: 0.05,
            xp: 1,
        };
        let mut offers = [offer()];
        game.lan_acting = None;
        game.merchant_traded(Some(95), &mut offers, &[0]);
        uses.0 = heard.lock().unwrap().len();
        game.lan_acting = Some(1);
        game.merchant_traded(Some(95), &mut offers, &[0]);
        uses.1 = heard.lock().unwrap().len();
    });
    assert_eq!(uses, (0, 1));
    assert_eq!(
        *heard.lock().unwrap(),
        [(
            95,
            "minecraft:villager".to_string(),
            "minecraft:bread".to_string(),
            1
        )]
    );
}

// ------------------------------------------------------------------ armor_stand_manipulate

struct ManipulateProbe {
    cancel: bool,
    heard: Arc<Mutex<Vec<(String, i32, String)>>>,
}
#[mod_api::__subscriptions]
impl Hooks for ManipulateProbe {
    fn armor_stand_manipulate(
        &self,
        _: &mut dyn ServerHost,
        event: &mut mod_api::ArmorStandManipulateEvent<'_>,
    ) -> Flow {
        self.heard.lock().unwrap().push((
            event.name.to_string(),
            event.stand_id,
            event.slot.to_string(),
        ));
        if self.cancel {
            Flow::Cancel
        } else {
            Flow::Continue
        }
    }
}

/// A server player putting a helmet on an armor stand: the listener hears player, stand and slot
/// first; cancelling leaves the stand bare and the helmet in the hand, otherwise the stand wears
/// it and the hand is empty.
#[test]
#[ignore = "daily"]
fn a_mod_can_stop_a_player_dressing_an_armor_stand() {
    for (cancel, worn, kept) in [(false, true, false), (true, false, true)] {
        let heard = Arc::new(Mutex::new(Vec::new()));
        let mut now = None;
        with_probe(
            ManipulateProbe {
                cancel,
                heard: heard.clone(),
            },
            |game| {
                creative_player(game);
                game.creative = false;
                game.options.dedicated = Some(Vec::new());
                game.lan_acting_uuid = Some(7);
                game.lan_acting_name = Some("Dresser".to_string());
                game.armor_stands
                    .push(horizon_client::entities::ArmorStand::new(
                        9,
                        Vec3::new(10.5, 64.0, -2.25),
                        0.0,
                    ));
                *game.held_mut() = Some(ItemStack::new("minecraft:iron_helmet", 1));
                game.interact_armor_stand(Some(crate::game::InteractTarget {
                    id: 9,
                    location: [0.0, 1.7, 0.0],
                }));
                now = Some((
                    game.armor_stands[0].equipment[5].is_some(),
                    game.held().is_some(),
                ));
            },
        );
        assert_eq!(now, Some((worn, kept)), "cancel {cancel}");
        assert_eq!(
            *heard.lock().unwrap(),
            [("Dresser".to_string(), 9, "head".to_string())]
        );
    }
}

// ------------------------------------------------------------------ living_jump_power, living_jump, living_fall

struct LoopProbe {
    jump_scale: f32,
    cancel_fall: bool,
    jumps: Arc<Mutex<u32>>,
}
#[mod_api::__subscriptions]
impl Hooks for LoopProbe {
    fn living_jump_power(
        &self,
        _: &dyn mod_api::LoopContext,
        event: &mut mod_api::LivingJumpPowerEvent<'_>,
    ) {
        event.power *= self.jump_scale;
    }
    fn living_jump(&self, _: &dyn mod_api::LoopContext, event: &mut mod_api::LivingJumpEvent<'_>) {
        if event.kind == "minecraft:player" {
            *self.jumps.lock().unwrap() += 1;
        }
    }
    fn living_fall(
        &self,
        _: &dyn mod_api::LoopContext,
        _: &mut mod_api::LivingFallEvent<'_>,
    ) -> Flow {
        if self.cancel_fall {
            Flow::Cancel
        } else {
            Flow::Continue
        }
    }
}

/// Runs the player's own movement loop: `warmup` ticks standing (or falling) from `start_y`, then
/// `jump_ticks` ticks with the jump key held; the player's height and health afterwards.
fn run_player_loop(
    game: &mut Game<'_>,
    start_y: f64,
    warmup: u32,
    held_ticks: u32,
    held: horizon_client::sprint::Keys,
) -> (Vec3, f32) {
    use horizon_client::{motion::MotionWorld, sprint::Keys};
    game.world
        .chunks
        .insert((0, 0), Arc::new(horizon_client::chunk::Chunk::empty(0, 0)));
    let stone = game
        .pack
        .assets
        .registry
        .default_state("minecraft:stone")
        .unwrap();
    for x in 3..=7 {
        for z in 3..=7 {
            game.world.set(x, 63, z, stone).unwrap();
        }
    }
    let mut player = PlayerMotion::new(game.motion, Vec3::new(5.5, start_y, 5.5)).unwrap();
    player.entity_id = 3;
    let mut world = MotionWorld {
        entities: &[],
        player: &mut player,
        scene: &mut game.world,
        assets: &game.pack.assets,
        collision_binding: game.collision,
        resources: game.motion,
        health: &game.health_resources,
        loop_context: &game.loop_context,
        damage_hooks: &game.damage_hooks,
        tag_items: Some(game.res.items()),
        block_registries: Some(&game.pack.block_registries),
    };
    for _ in 0..warmup {
        world.controlled_simulation_tick(Keys::default()).unwrap();
    }
    for _ in 0..held_ticks {
        world.controlled_simulation_tick(held).unwrap();
    }
    (player.position, player.health.health())
}

/// A jump from the ground: a mod doubling `living_jump_power` doubles the first tick's rise, and
/// `living_jump` is heard once for the jump (not while standing).
#[test]
#[ignore = "daily"]
fn a_mod_scales_the_power_of_the_players_jump() {
    crate::game::in_own_process(
        "game::neoforge_coverage_entities_tests::a_mod_scales_the_power_of_the_players_jump",
        || {
            crate::entry::install_client_hooks();
            let mut rises = Vec::new();
            for scale in [1.0, 2.0] {
                let jumps = Arc::new(Mutex::new(0));
                let mut y = 0.0;
                with_probe(
                    LoopProbe {
                        jump_scale: scale,
                        cancel_fall: false,
                        jumps: jumps.clone(),
                    },
                    |game| {
                        let jump = horizon_client::sprint::Keys {
                            jump: true,
                            ..Default::default()
                        };
                        y = run_player_loop(game, 64.0, 3, 1, jump).0.y
                    },
                );
                assert_eq!(*jumps.lock().unwrap(), 1, "scale {scale}");
                rises.push(y - 64.0);
            }
            assert!(rises[0] > 0.2, "{rises:?}");
            assert!((rises[1] / rises[0] - 2.0).abs() < 0.1, "{rises:?}");
        },
    );
}

/// A fall from 8 blocks hurts the player; a mod cancelling `living_fall` spares them.
#[test]
#[ignore = "daily"]
fn a_mod_cancelling_living_fall_spares_the_player_the_damage() {
    crate::game::in_own_process(
        "game::neoforge_coverage_entities_tests::a_mod_cancelling_living_fall_spares_the_player_the_damage",
        || {
            crate::entry::install_client_hooks();
            let mut health = Vec::new();
            for cancel_fall in [false, true] {
                let mut now = 0.0;
                with_probe(
                    LoopProbe {
                        jump_scale: 1.0,
                        cancel_fall,
                        jumps: Arc::default(),
                    },
                    |game| {
                        now = run_player_loop(game, 72.0, 40, 0, Default::default()).1
                    },
                );
                health.push(now);
            }
            assert!(health[0] < 20.0, "{health:?}");
            assert_eq!(health[1], 20.0, "{health:?}");
        },
    );
}

// ------------------------------------------------------------------ raid_spawn_wave

struct WaveProbe(Arc<Mutex<Vec<(i32, [i32; 3], i32, usize)>>>);
#[mod_api::__subscriptions]
impl Hooks for WaveProbe {
    fn raid_spawn_wave(&self, _: &mut dyn ServerHost, event: &mut mod_api::RaidSpawnWaveEvent) {
        self.0
            .lock()
            .unwrap()
            .push((event.raid, event.pos, event.wave, event.raiders));
    }
}

/// A raid wave of a pillager, a vindicator and a ravager carrying a witch: four mobs stand at the
/// wave's position, and the listener hears the raid, the position, the wave and 3 raiders (the
/// rider is not counted).
#[test]
#[ignore = "daily"]
fn a_raid_wave_puts_its_raiders_in_the_level_and_is_reported() {
    use horizon_client::raid::{RaiderType, Spawn};
    let heard = Arc::new(Mutex::new(Vec::new()));
    let mut kinds = Vec::new();
    with_probe(WaveProbe(heard.clone()), |game| {
        game.options.dedicated = Some(Vec::new());
        game.world
            .chunks
            .insert((0, 0), Arc::new(horizon_client::chunk::Chunk::empty(0, 0)));
        game.spawn_wave(
            4,
            [8, 64, 8],
            2,
            &[
                Spawn {
                    kind: RaiderType::Pillager,
                    leader: true,
                    rider: None,
                },
                Spawn {
                    kind: RaiderType::Vindicator,
                    leader: false,
                    rider: None,
                },
                Spawn {
                    kind: RaiderType::Ravager,
                    leader: false,
                    rider: Some(RaiderType::Witch),
                },
            ],
        );
        kinds = game.mobs.iter().map(|m| m.kind.id.to_string()).collect();
        kinds.sort();
    });
    assert_eq!(
        kinds,
        [
            "minecraft:pillager",
            "minecraft:ravager",
            "minecraft:vindicator",
            "minecraft:witch"
        ]
    );
    assert_eq!(*heard.lock().unwrap(), [(4, [8, 64, 8], 2, 3)]);
}

// ------------------------------------------------------------------ target_hit

struct TargetProbe(Arc<Mutex<Vec<([i32; 3], i32)>>>);
#[mod_api::__subscriptions]
impl Hooks for TargetProbe {
    fn target_hit(&self, _: &mut dyn ServerHost, event: &mut mod_api::TargetHitEvent<'_>) {
        self.0.lock().unwrap().push((event.pos, event.strength));
    }
}

/// An arrow flying into a target block powers it: the block's `power` is what the listener was
/// told, and a player's arrow counts it as a target hit statistic.
#[test]
#[ignore = "daily"]
fn an_arrow_hitting_a_target_block_is_reported_with_the_power_it_gave() {
    use horizon_client::{
        mobs::Who,
        projectiles::{Projectile, ProjectileKind},
    };
    let heard = Arc::new(Mutex::new(Vec::new()));
    let mut power = String::new();
    with_probe(TargetProbe(heard.clone()), |game| {
        game.options.dedicated = Some(Vec::new());
        creative_player(game);
        game.world
            .chunks
            .insert((0, 0), Arc::new(horizon_client::chunk::Chunk::empty(0, 0)));
        let target = game
            .pack
            .assets
            .registry
            .default_state("minecraft:target")
            .unwrap();
        game.world.set(8, 64, 8, target).unwrap();
        let mut arrow = Projectile::new(
            ProjectileKind::Arrow {
                base_damage: 2.0,
                critical: false,
                effect: None,
            },
            Vec3::new(5.5, 64.5, 8.5),
            Some(Who::Player),
        );
        arrow.shoot_own([1.0, 0.0, 0.0], 3.0, 0.0);
        game.spawn_projectile(arrow, &ItemStack::new("minecraft:arrow", 1));
        for _ in 0..10 {
            game.tick_projectiles_now().unwrap();
            if !heard.lock().unwrap().is_empty() {
                break;
            }
        }
        let state = game
            .pack
            .assets
            .registry
            .state(game.world.block(8, 64, 8))
            .cloned()
            .unwrap();
        power = state.properties.get("power").cloned().unwrap_or_default();
    });
    let heard = heard.lock().unwrap();
    assert_eq!(heard.len(), 1, "{heard:?}");
    assert_eq!(heard[0].0, [8, 64, 8]);
    assert!((1..=15).contains(&heard[0].1));
    assert_eq!(power, heard[0].1.to_string());
}

// ------------------------------------------------------------------ living_flying_speed

struct FlySpeedProbe(f32);
#[mod_api::__subscriptions]
impl Hooks for FlySpeedProbe {
    fn living_flying_speed(
        &self,
        _: &dyn mod_api::LoopContext,
        event: &mut mod_api::LivingFlyingSpeedEvent<'_>,
    ) {
        event.speed *= self.0;
    }
}

/// A player in the air pushing forward steers with the flying speed (0.02 a tick): a mod tripling
/// it triples how far the first airborne tick carries them.
#[test]
#[ignore = "daily"]
fn a_mod_scales_how_hard_an_airborne_player_steers() {
    crate::game::in_own_process(
        "game::neoforge_coverage_entities_tests::a_mod_scales_how_hard_an_airborne_player_steers",
        || {
            crate::entry::install_client_hooks();
            let mut carried = Vec::new();
            for scale in [1.0, 3.0] {
                let mut moved = 0.0;
                with_probe(FlySpeedProbe(scale), |game| {
                    let forward = horizon_client::sprint::Keys {
                        forward: true,
                        ..Default::default()
                    };
                    let at = run_player_loop(game, 80.0, 0, 1, forward).0;
                    moved = ((at.x - 5.5).powi(2) + (at.z - 5.5).powi(2)).sqrt();
                });
                carried.push(moved);
            }
            assert!(carried[0] > 0.0, "{carried:?}");
            assert!((carried[1] / carried[0] - 3.0).abs() < 0.15, "{carried:?}");
        },
    );
}

// ------------------------------------------------------------------ potion_splash

struct SplashProbe(Arc<Mutex<Vec<(String, [f64; 3])>>>);
#[mod_api::__subscriptions]
impl Hooks for SplashProbe {
    fn potion_splash(&self, _: &mut dyn ServerHost, event: &mut mod_api::PotionSplashEvent<'_>) {
        self.0
            .lock()
            .unwrap()
            .push((event.item.to_string(), event.pos));
    }
}

/// A player throws a splash potion at the ground and an experience bottle after it: the potion
/// lands near where it was thrown and its effects apply there, the listener is told once with
/// the item and the landing point; the experience bottle (no potion) is not reported.
#[test]
#[ignore = "daily"]
fn a_thrown_splash_potion_is_reported_where_it_lands() {
    let heard = Arc::new(Mutex::new(Vec::new()));
    let mut left = usize::MAX;
    with_probe(SplashProbe(heard.clone()), |game| {
        game.options.dedicated = Some(Vec::new());
        game.world
            .chunks
            .insert((0, 0), Arc::new(horizon_client::chunk::Chunk::empty(0, 0)));
        let stone = game.pack.assets.registry.default_state("minecraft:stone").unwrap();
        for x in 3..=7 {
            for z in 3..=7 {
                game.world.set(x, 63, z, stone).unwrap();
            }
        }
        game.creative = false;
        game.player = Some(PlayerMotion::new(game.motion, Vec3::new(5.5, 64.0, 5.5)).unwrap());
        game.previous_position = game.player.as_ref().expect("a player").position;
        game.pitch = 90.0;
        for item in ["minecraft:splash_potion", "minecraft:experience_bottle"] {
            let mut stack = ItemStack::new(item, 1);
            if item == "minecraft:splash_potion" {
                stack = stack.with_potion("minecraft:awkward");
            }
            game.use_potion_item(&stack).unwrap();
            for _ in 0..40 {
                game.tick_projectiles_now().unwrap();
            }
        }
        left = game.creatures.projectiles.len();
    });
    assert_eq!(left, 0, "both landed");
    let heard = heard.lock().unwrap();
    assert_eq!(heard.len(), 1, "{heard:?}");
    assert_eq!(heard[0].0, "minecraft:splash_potion");
    assert!((heard[0].1[0] - 5.5).abs() < 2.0 && (heard[0].1[2] - 5.5).abs() < 2.0);
    assert!(heard[0].1[1] > 62.5 && heard[0].1[1] < 66.0, "{heard:?}");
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
