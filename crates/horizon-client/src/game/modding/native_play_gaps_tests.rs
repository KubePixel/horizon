//! The server gameplay gaps closed together: `enchantment_modify_value`,
//! `living_hidden_effect` and `living_set_effect_duration`, `entity_set_fire_ticks`,
//! `level_event_play`, and `player_set_camera` with `player_camera_entity`.
use super::native_entity_refs::tests::with_game;
use super::native_guest_turn_tests::with_guests;
use horizon_client::mobs::Mob;
use horizon_core::geometry::Vec3;
use horizon_items::items::ItemStack;
use horizon_world::level::LevelEvent;
use mod_api::{ActiveEffect, EntityRef, Flow, Hooks, ModEntry, ServerHost};
use std::sync::{Arc, Mutex};

fn with_probe(probe: impl Hooks + 'static, test: impl FnOnce(&mut super::Game<'_>)) {
    let mods: mod_api::Mods = vec![ModEntry::new("play_gaps", Box::new(probe))].into();
    mod_platform::testing::with_mods(mods.clone(), || {
        crate::game::api_values::install_parts(&mods).unwrap();
        with_game(test);
    });
}

fn zombie(game: &mut super::Game<'_>, id: u32) -> mod_api::LivingRef {
    let kind = game
        .res
        .mob_types()
        .get("minecraft:zombie")
        .unwrap()
        .clone();
    game.mobs.push(Mob::new(id, kind, Vec3::ZERO, 0.0));
    game.living(game.entity(id).unwrap()).unwrap()
}

struct Quiet;
#[mod_api::__subscriptions]
impl Hooks for Quiet {}

/// `EnchantmentHelper.modifyDamage` through the host: sharpness V adds 3 to the damage, a
/// component the stack has no effect for, and an unenchanted stack, leave the base alone, and
/// asking twice gives the same answer.
#[test]
#[ignore = "daily"]
fn enchantment_modify_value_runs_a_stacks_value_effects() {
    use crate::game::api_values::TryIntoApi;
    with_probe(Quiet, |game| {
        let mut sword = ItemStack::new("minecraft:diamond_sword", 1);
        let plain: mod_api::ItemStack = sword.try_into_api().unwrap();
        sword.data_mut().enchantments = vec![(Arc::from("minecraft:sharpness"), 5)];
        let sharp: mod_api::ItemStack = sword.try_into_api().unwrap();
        let victim = zombie(game, 31).entity();
        let host: &dyn ServerHost = game;
        let run =
            |stack, component, victim| host.enchantment_modify_value(stack, component, 5.0, victim);
        assert_eq!(run(&sharp, "minecraft:damage", Some(victim)), 8.0);
        assert_eq!(run(&sharp, "minecraft:damage", Some(victim)), 8.0);
        assert_eq!(run(&sharp, "minecraft:damage", None), 8.0);
        assert_eq!(run(&sharp, "minecraft:knockback", Some(victim)), 5.0);
        assert_eq!(run(&sharp, "mod:not_a_component", None), 5.0);
        assert_eq!(run(&plain, "minecraft:damage", Some(victim)), 5.0);
    });
}

/// `MobEffectInstance.hiddenEffect` and `duration` through the host: a stronger, shorter
/// speed hides the longer weaker one, whose instance reads back; the duration setter changes
/// the active instance only and refuses what vanilla's field could not hold.
#[test]
#[ignore = "daily"]
fn a_hidden_effect_reads_back_and_a_duration_is_set() {
    with_probe(Quiet, |game| {
        let mob = zombie(game, 32);
        let key = mod_platform::__private::part_tests::effect_key("minecraft:speed");
        let speed = |amplifier, ticks| ActiveEffect::new(key, ticks, amplifier, false, true, true);
        assert_eq!(game.living_hidden_effect(mob, key), None);
        assert!(game.living_add_effect(mob, &speed(0, 1000)));
        assert_eq!(
            game.living_hidden_effect(mob, key),
            None,
            "nothing hidden yet"
        );
        assert!(game.living_add_effect(mob, &speed(1, 100)));
        let active = game.living_effect(mob, key).unwrap();
        assert_eq!((active.amplifier, active.duration), (1, 100));
        let hidden = game.living_hidden_effect(mob, key).unwrap();
        assert_eq!((hidden.amplifier, hidden.duration), (0, 1000));
        assert!(game.living_set_effect_duration(mob, key, 40));
        let active = game.living_effect(mob, key).unwrap();
        assert_eq!((active.amplifier, active.duration), (1, 40));
        assert_eq!(game.living_hidden_effect(mob, key).unwrap().duration, 1000);
        assert!(game.living_set_effect_duration(mob, key, -1), "infinite");
        assert_eq!(game.living_effect(mob, key).unwrap().duration, -1);
        assert!(!game.living_set_effect_duration(mob, key, -2));
        let other = mod_platform::__private::part_tests::effect_key("minecraft:slowness");
        assert!(!game.living_set_effect_duration(mob, other, 10));
        assert_eq!(game.living_hidden_effect(mob, other), None);
    });
}

/// Cancels a rise to 100 ticks and halves the rest, as a wet-entity check would.
struct FireProbe(Arc<Mutex<Vec<(i32, i32)>>>);
#[mod_api::__subscriptions]
impl Hooks for FireProbe {
    fn entity_set_fire_ticks(
        &self,
        _: &mut dyn ServerHost,
        event: &mut mod_api::EntitySetFireTicksEvent,
    ) -> Flow {
        self.0
            .lock()
            .unwrap()
            .push((event.current, event.requested));
        if event.requested == 100 {
            return Flow::Cancel;
        }
        event.requested /= 2;
        Flow::Continue
    }
}

/// A mod vetoes and adjusts a rise in fire, through the host setter and through the engine's
/// own ignition of a mob; a fall (`clear_fire`) is not asked.
#[test]
#[ignore = "daily"]
fn a_mod_vetoes_and_adjusts_a_rise_in_fire() {
    let asked = Arc::new(Mutex::new(Vec::new()));
    with_probe(FireProbe(asked.clone()), |game| {
        let mob = zombie(game, 33);
        let entity = mob.entity();
        assert!(!game.entity_set_remaining_fire_ticks(entity, 100), "vetoed");
        assert_eq!(game.entity_fire_ticks(entity), Some(0));
        assert!(game.entity_set_remaining_fire_ticks(entity, 60));
        assert_eq!(game.entity_fire_ticks(entity), Some(30), "halved");
        assert!(game.entity_clear_fire(entity));
        assert_eq!(game.entity_fire_ticks(entity), Some(0));
        // The engine's ignition: a sun or lava check writes the field during the mob tick.
        let watch = game.fire_watch();
        game.mobs
            .iter_mut()
            .find(|m| m.id == 33)
            .unwrap()
            .fire_ticks = 100;
        game.fire_settle(watch);
        assert_eq!(
            game.entity_fire_ticks(entity),
            Some(0),
            "the ignition is vetoed"
        );
        let watch = game.fire_watch();
        game.mobs
            .iter_mut()
            .find(|m| m.id == 33)
            .unwrap()
            .fire_ticks = 80;
        game.fire_settle(watch);
        assert_eq!(game.entity_fire_ticks(entity), Some(40));
    });
    assert_eq!(
        *asked.lock().unwrap(),
        [(0, 100), (0, 60), (0, 100), (0, 80)]
    );
}

/// Drops block-break particles (2001) and moves every other event up a block.
struct EventProbe(Arc<Mutex<Vec<(i32, [i32; 3], i32)>>>);
#[mod_api::__subscriptions]
impl Hooks for EventProbe {
    fn level_event_play(
        &self,
        _: &mut dyn ServerHost,
        event: &mut mod_api::LevelEventPlayEvent<'_>,
    ) -> Flow {
        self.0
            .lock()
            .unwrap()
            .push((event.id, *event.pos, event.data));
        if event.id == 2001 {
            return Flow::Cancel;
        }
        event.pos[1] += 1;
        Flow::Continue
    }
}

/// `ServerLevel.levelEvent` as the mods see it: the cancelled event never plays, the moved one
/// plays at its new position, and the events that are not level events pass untouched.
#[test]
#[ignore = "daily"]
fn a_mod_drops_and_moves_the_levels_events() {
    let heard = Arc::new(Mutex::new(Vec::new()));
    with_probe(EventProbe(heard.clone()), |game| {
        let at = horizon_core::position::BlockPos::new(1, 64, 2);
        let level_event = |id, data| LevelEvent::LevelEvent {
            id,
            pos: at,
            data,
            source: None,
        };
        let kept = game.filter_level_events(vec![
            level_event(2001, 7),
            level_event(1009, 0),
            LevelEvent::DropResources {
                pos: at,
                state: horizon_world::registry::BlockStateId(0),
            },
        ]);
        assert_eq!(kept.len(), 2);
        assert!(matches!(
            kept[0],
            LevelEvent::LevelEvent { id: 1009, pos, data: 0, .. }
                if pos == horizon_core::position::BlockPos::new(1, 65, 2)
        ));
        assert!(matches!(kept[1], LevelEvent::DropResources { .. }));
    });
    assert_eq!(
        *heard.lock().unwrap(),
        [(2001, [1, 64, 2], 7), (1009, [1, 64, 2], 0)]
    );
}

/// `ServerPlayer.setCamera` and `getCamera` through the host: a guest's view moves to another
/// player and back, a gone or foreign target is refused, and the camera of a player who is no
/// spectator is a camera all the same.
#[test]
#[ignore = "daily"]
fn a_mod_points_a_players_camera_at_an_entity_and_back() {
    mod_platform::testing::with_mods(Vec::<ModEntry>::new().into(), || {
        with_guests(|game| {
            let player = game.player(12).unwrap();
            let target = game.player(13).unwrap().entity();
            let own = player.entity();
            assert_eq!(game.player_camera_entity(player), Some(own));
            assert!(game.player_set_camera(player, Some(target)));
            assert_eq!(game.player_camera_entity(player), Some(target));
            assert!(game.player_set_camera(player, Some(target)), "no change");
            let gone = EntityRef::new(own.epoch(), 9999);
            assert!(!game.player_set_camera(player, Some(gone)));
            assert_eq!(game.player_camera_entity(player), Some(target), "kept");
            assert!(
                game.player_set_camera(player, Some(own)),
                "own ref is the way back"
            );
            assert_eq!(game.player_camera_entity(player), Some(own));
            assert!(game.player_set_camera(player, Some(target)));
            assert!(game.player_set_camera(player, None));
            assert_eq!(game.player_camera_entity(player), Some(own));
        });
    });
}

/// Fabric's `FULL_CHUNK_STATUS_CHANGE`: a forced chunk's ticket level walks the status bands,
/// and the mod hears each crossing once, from the ticket level, not each level change.
#[test]
#[ignore = "daily"]
fn a_forced_chunk_tells_its_full_status_changes() {
    #[derive(Clone, Default)]
    struct Heard(Arc<Mutex<Vec<([i32; 2], mod_api::FullChunkStatus, mod_api::FullChunkStatus)>>>);
    #[mod_api::__subscriptions]
    impl Hooks for Heard {
        fn chunk_full_status_changed(&self, _: &mut dyn ServerHost, event: &mut mod_api::ChunkFullStatusChangedEvent) {
            self.0.lock().unwrap().push((event.chunk.pos(), event.old, event.new));
        }
    }
    use mod_api::FullChunkStatus::{BlockTicking, EntityTicking, Full, Inaccessible};
    let heard = Heard::default();
    with_probe(heard.clone(), |game| {
        game.tickets.record_changes(true);
        game.tickets.update(Some(crate::ticket_levels::Sources {
            forced: vec![(0, 0)],
            ..Default::default()
        }));
        game.run_chunk_ticket_level_updates();
        let told = heard.0.lock().unwrap().clone();
        let at = |pos: [i32; 2]| told.iter().filter(|t| t.0 == pos).map(|t| (t.1, t.2)).collect::<Vec<_>>();
        assert_eq!(at([0, 0]), [(Inaccessible, EntityTicking)]);
        assert_eq!(at([1, 0]), [(Inaccessible, BlockTicking)]);
        assert_eq!(at([2, 0]), [(Inaccessible, Full)]);
        assert!(told.iter().all(|t| t.1 != t.2));
        heard.0.lock().unwrap().clear();
        game.tickets.update(Some(crate::ticket_levels::Sources::default()));
        game.run_chunk_ticket_level_updates();
        let told = heard.0.lock().unwrap().clone();
        assert!(told.contains(&([0, 0], EntityTicking, Inaccessible)), "{told:?}");
    });
}
