#![cfg(test)]
//! Two players on one horse (Ride Together): a `vehicle_can_add_passenger` listener seats a
//! second player on a ridden horse and `passenger_position` puts them behind the first;
//! without a listener the horse takes one rider, as `Entity.canAddPassenger` says.
use super::commands::Target;
use super::native_guest_turn_tests::with_guests;
use horizon_client::{items::ItemStack, mobs::Mob};
use horizon_core::geometry::Vec3;

const HORSE: u32 = 42;
/// Where a player sits on a horse at (3, 64, 5) facing south: the horse's float attachment
/// less the player's 0.6.
const SEAT: [f64; 3] = [3.0, 64.0 + (1.44375_f32 as f64 - 0.6), 5.0];

/// Ride Together's rules: two riders on a horse, the second half a block behind.
struct RideTogether;
#[mod_api::__subscriptions]
impl mod_api::Hooks for RideTogether {
    fn vehicle_can_add_passenger(
        &self,
        _: &dyn mod_api::Host,
        e: &mut mod_api::VehicleCanAddPassengerEvent<'_>,
    ) {
        if e.kind == "minecraft:horse" {
            e.allowed = e.passengers < 2;
        }
    }
    fn passenger_position(
        &self,
        _: &dyn mod_api::Host,
        e: &mut mod_api::PassengerPositionEvent<'_>,
    ) {
        if e.index == 1 {
            let yaw = f64::from(e.yaw).to_radians();
            e.seat[0] += yaw.sin() * 0.5;
            e.seat[2] -= yaw.cos() * 0.5;
        }
    }
}

/// Guest 12 rides a tamed saddled horse, then guest 13 tries to: whether 13 got on, and
/// where each guest sits.
fn second_rider(game: &mut crate::game::Game<'_>) -> (bool, [f64; 3], [f64; 3]) {
    let kind = game.res.mob_types().get("minecraft:horse").unwrap().clone();
    let mut horse = Mob::new(HORSE, kind, Vec3::new(3.0, 64.0, 5.0), 0.0);
    horse.extra.tame = true;
    horse.set_saddle(Some(ItemStack::new("minecraft:saddle", 1)));
    game.mobs.push(horse);
    assert!(game.start_riding_target(Target::Guest(12), Target::Mob(HORSE), false));
    game.guest_boarded(12, None);
    let boarded = game.start_riding_target(Target::Guest(13), Target::Mob(HORSE), false);
    game.guest_boarded(13, None);
    let hub = &game.lan.as_ref().unwrap().hub;
    let (first, second) = (hub.guest(12).unwrap(), hub.guest(13).unwrap());
    assert_eq!(first.vehicle, Some(HORSE));
    assert_eq!(
        second.vehicle.is_some(),
        boarded,
        "the hub agrees with the answer"
    );
    (boarded, first.position, second.position)
}

#[test]
#[ignore = "daily"]
fn a_mod_seats_a_second_player_behind_the_first_on_a_horse() {
    with_guests(|game| {
        let (boarded, first, _) = second_rider(game);
        assert!(!boarded, "vanilla: a horse takes one rider");
        assert_eq!(first, SEAT);
    });
    let mods: mod_api::Mods = vec![mod_api::ModEntry::new(
        "ridetogether",
        Box::new(RideTogether),
    )]
    .into();
    mod_platform::testing::with_mods(mods, || {
        with_guests(|game| {
            let (boarded, first, second) = second_rider(game);
            assert!(boarded, "the listener makes room for a second rider");
            assert_eq!(first, SEAT, "the first rider keeps vanilla's seat");
            assert_eq!(
                second,
                [SEAT[0], SEAT[1], SEAT[2] - 0.5],
                "half a block behind"
            );
            let horse = game.entity(HORSE).unwrap();
            let order: Vec<u32> = game
                .entity_passengers(horse)
                .unwrap()
                .iter()
                .map(|p| p.id())
                .collect();
            assert_eq!(order, [12, 13]);
            let driver = game.entity_controlling_passenger(horse).unwrap();
            assert_eq!(driver.entity().id(), 12, "the first rider steers");
        });
    });
}
