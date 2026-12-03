//! `IEntityExtension.shouldRiderSit`, `canRiderInteract` and `captureDrops`: the entity part
//! methods `rider_sits` and `rider_can_interact`, and the drop capture host methods.
use super::native_entity_refs::tests::{run_fresh_cases, with_game};
use crate::game::api_values::test_snapshot;
use horizon_client::{items::ItemStack, mobs::Mob};
use horizon_core::geometry::Vec3;

/// A pig whose rider stands and may not click.
struct StandingPig;
#[mod_api::horizon_part]
impl mod_api::EntityPart for StandingPig {
    fn rider_sits(&self, _: &dyn mod_api::Host, event: &mut mod_api::RiderSitsEvent<'_>) {
        assert_eq!(event.kind, "minecraft:pig");
        event.sits = false;
    }
    fn rider_can_interact(
        &self,
        _: &dyn mod_api::ClientHost,
        event: &mut mod_api::RiderCanInteractEvent<'_>,
    ) {
        event.allowed = false;
    }
    fn rider_under_fluid(&self, _: &dyn mod_api::Host, event: &mut mod_api::RiderUnderFluidEvent<'_>) {
        assert_eq!(event.fluid, "minecraft:water");
        event.stays = false;
    }
}
struct RiderMod;
#[mod_api::__subscriptions]
impl mod_api::Hooks for RiderMod {
    fn register(&self, r: &mut dyn mod_api::Registrar, _: &mod_api::RegistrationContext) {
        r.entity_part("minecraft:pig", StandingPig);
    }
}

fn install() {
    let entries = vec![mod_api::ModEntry::new("riders", Box::new(RiderMod))];
    mod_platform::__private::install(entries.into());
    crate::game::api_values::install_parts(&[mod_api::ModEntry::new("riders", Box::new(RiderMod))])
        .unwrap();
}

fn add(game: &mut crate::game::Game<'_>, id: u32, kind: &str, x: f64) {
    let kind = game.res.mob_types().get(kind).unwrap().clone();
    game.mobs
        .push(Mob::new(id, kind, Vec3::new(x, 64.0, 0.5), 0.0));
}

/// A passenger of a pig whose part says it stands is drawn standing; one on a cow sits.
#[test]
#[ignore = "daily"]
fn a_vehicle_part_stands_its_rider_up() {
    if run_fresh_cases(
        "game::rider_parts_tests::a_vehicle_part_stands_its_rider_up",
        "HORIZON_RIDER_SITS_CHILD",
        &["valid"],
    ) {
        return;
    }
    install();
    with_game(|game| {
        game.resolve_parts().unwrap();
        game.next_entity = game.next_entity.max(4);
        add(game, 1, "minecraft:pig", 0.5);
        add(game, 2, "minecraft:zombie", 0.5);
        add(game, 3, "minecraft:cow", 4.5);
        add(game, 4, "minecraft:zombie", 4.5);
        for (rider, vehicle) in [(2, 1), (4, 3)] {
            let m = game.mobs.iter_mut().find(|m| m.id == rider).unwrap();
            m.extra.mount = Some(vehicle);
            m.extra.passenger = true;
        }
        game.sync_rider_poses();
        let sits = |game: &crate::game::Game<'_>, id| {
            game.mobs.iter().find(|m| m.id == id).unwrap().extra.sits()
        };
        assert!(!sits(game, 2), "the pig's rider stands");
        assert!(sits(game, 4), "the cow's rider sits");
    });
}

/// Whoever rides a pig whose part refuses cannot use items or attack; riding a cow, or
/// nothing, leaves the hands free.
#[test]
#[ignore = "daily"]
fn a_vehicle_part_keeps_its_riders_hands_busy() {
    if run_fresh_cases(
        "game::rider_parts_tests::a_vehicle_part_keeps_its_riders_hands_busy",
        "HORIZON_RIDER_INTERACT_CHILD",
        &["valid"],
    ) {
        return;
    }
    install();
    with_game(|game| {
        game.resolve_parts().unwrap();
        game.next_entity = game.next_entity.max(2);
        add(game, 1, "minecraft:pig", 0.5);
        add(game, 2, "minecraft:cow", 4.5);
        assert!(game.rider_may_interact(), "no ride");
        game.riding = Some(2);
        assert!(game.rider_may_interact(), "a cow has no part");
        game.riding = Some(1);
        assert!(!game.rider_may_interact());
        assert!(game.hands_busy());
    });
}

/// A captured entity's drops are kept, not spawned, until taken; then it drops as before.
#[test]
#[ignore = "daily"]
fn captured_drops_wait_for_the_mod_to_take_them() {
    with_game(|game| {
        game.next_entity = game.next_entity.max(5);
        add(game, 5, "minecraft:zombie", 3.5);
        let mob = game.entity(5).unwrap();
        let stack = || test_snapshot(&ItemStack::new("minecraft:carrot", 2));
        assert_eq!(mob.take_captured_drops(game), None, "not capturing yet");
        assert!(mob.capture_drops(game));
        assert!(!mob.capture_drops(game), "one capture at a time");
        let before = game.dropped.len();
        assert_eq!(mob.spawn_at_location(game, stack(), 0.5), Ok(None));
        assert_eq!(game.dropped.len(), before, "nothing spawned");
        let taken = mob.take_captured_drops(game).unwrap();
        assert_eq!(taken.len(), 1);
        assert_eq!(taken[0].count(), 2);
        let spawned = mob.spawn_at_location(game, stack(), 0.5).unwrap();
        assert!(spawned.is_some(), "after the capture it spawns again");
    });
}

/// A pig's part throws its rider off in water though the pig is not in the tag; a cow has no
/// part and keeps the tag's answer.
#[test]
#[ignore = "daily"]
fn a_vehicle_part_decides_if_its_rider_stays_under_water() {
    if run_fresh_cases(
        "game::rider_parts_tests::a_vehicle_part_decides_if_its_rider_stays_under_water",
        "HORIZON_RIDER_FLUID_CHILD",
        &["valid"],
    ) {
        return;
    }
    install();
    with_game(|game| {
        game.resolve_parts().unwrap();
        game.next_entity = game.next_entity.max(4);
        add(game, 1, "minecraft:pig", 0.5);
        add(game, 2, "minecraft:zombie", 0.5);
        add(game, 3, "minecraft:cow", 4.5);
        add(game, 4, "minecraft:zombie", 4.5);
        assert!(game.mount_throws_rider(1, 2, false), "the pig's part throws");
        assert!(!game.mount_throws_rider(3, 4, false), "a cow keeps vanilla's answer");
        assert!(game.mount_throws_rider(3, 4, true), "the tag still throws");
    });
}

/// The host asks the vehicle's part for every rider: a guest on the pig has busy hands and is
/// told to stand, one on a cow neither.
#[test]
#[ignore = "daily"]
fn the_host_answers_rider_parts_for_its_guests() {
    if run_fresh_cases(
        "game::rider_parts_tests::the_host_answers_rider_parts_for_its_guests",
        "HORIZON_RIDER_GUEST_CHILD",
        &["valid"],
    ) {
        return;
    }
    install();
    with_game(|game| {
        game.resolve_parts().unwrap();
        game.next_entity = game.next_entity.max(3);
        add(game, 1, "minecraft:pig", 0.5);
        add(game, 3, "minecraft:cow", 4.5);
        let player = crate::game::native_player_death::tests::add_guest(game);
        let id = player.entity().id() as i32;
        let ride = |game: &mut crate::game::Game<'_>, vehicle| {
            game.lan
                .as_mut()
                .unwrap()
                .hub
                .guests
                .update(0, |guest| guest.vehicle = Some(vehicle));
            let mut riding = horizon_client::lan::entity::Riding::default();
            riding.add(vehicle as i32, id);
            riding
        };
        let riding = ride(game, 1);
        assert!(!game.guest_rider_may_interact(0), "the pig's guest may not click");
        assert_eq!(game.standing_riders_to_tell(&riding), [id]);
        let riding = ride(game, 3);
        assert!(game.guest_rider_may_interact(0));
        assert!(game.standing_riders_to_tell(&riding).is_empty());
    });
}
