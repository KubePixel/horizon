#![cfg(test)]
//! `ItemPart::sweep_hit_box` (NeoForge's `IItemExtension.getSweepHitBox`).
use super::Game;
use super::mace::Spared;
use horizon_client::items::ItemStack;
use horizon_core::geometry::{Aabb, Axis, Vec3};
use mod_api::{Host, ItemPart, Registrar, RegistrationContext, SweepHitBoxEvent};

/// Grows the sweep's box by `.0` more blocks across; a NaN answer is ignored.
#[derive(Clone)]
struct Reach(f64);

#[mod_api::horizon_part]
impl ItemPart for Reach {
    fn sweep_hit_box(&self, _: &dyn Host, event: &mut SweepHitBoxEvent<'_>) {
        // The attacker and the struck entity are told.
        assert!(event.player.is_some() && event.target.is_some());
        for axis in [0, 2] {
            event.hit_min[axis] -= self.0;
            event.hit_max[axis] += self.0;
        }
    }
}

struct Mod;

#[mod_api::__subscriptions]
impl mod_api::Hooks for Mod {
    fn register(&self, r: &mut dyn Registrar, _: &RegistrationContext) {
        let iron = r.item_key("minecraft:iron_sword");
        r.item_part(iron, Reach(2.0));
        let gold = r.item_key("minecraft:golden_sword");
        r.item_part(gold, Reach(f64::NAN));
    }
}

#[test]
#[ignore = "daily"]
fn a_weapon_part_widens_the_sweep() {
    crate::game::in_own_process(
        "game::sweep_hit_box_tests::a_weapon_part_widens_the_sweep",
        isolated,
    );
}

fn isolated() {
    use crate::game::native_entity_refs::tests::with_game;
    let target = Aabb::new(Vec3::new(0.0, 64.0, 0.0), Vec3::new(1.0, 66.0, 1.0));
    let width = |game: &Game<'_>, item: Option<&str>| {
        let weapon = item.map(|item| ItemStack::new(item, 1));
        let area = game.sweep_area(weapon.as_ref(), target, Spared::Mob(77));
        (
            area.max(Axis::X) - area.min(Axis::X),
            area.max(Axis::Y) - area.min(Axis::Y),
        )
    };
    // Without parts: vanilla's box, 1 wider on each side and 0.25 taller each way.
    with_game(|game: &mut Game<'_>| {
        assert_eq!(width(game, Some("minecraft:iron_sword")), (3.0, 2.5));
        assert_eq!(width(game, None), (3.0, 2.5));
    });
    let mods: mod_api::Mods = vec![mod_api::ModEntry::new("reach", Box::new(Mod))].into();
    mod_platform::testing::with_mods(mods.clone(), || {
        crate::game::api_values::install_parts(&mods).unwrap();
        with_game(|game: &mut Game<'_>| {
            assert_eq!(
                width(game, Some("minecraft:iron_sword")),
                (7.0, 2.5),
                "its part's box"
            );
            assert_eq!(
                width(game, Some("minecraft:diamond_sword")),
                (3.0, 2.5),
                "no part"
            );
            assert_eq!(
                width(game, Some("minecraft:golden_sword")),
                (3.0, 2.5),
                "NaN ignored"
            );
        });
    });
}
