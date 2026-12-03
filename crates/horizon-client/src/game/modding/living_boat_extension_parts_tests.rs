//! `ILivingEntityExtension.onDamageTaken` and `IAbstractBoatExtension.canBoatInFluid` as entity
//! part methods: asked of the entity's own type only.
use super::entity::damage_level_of;
use super::native_entity_refs::tests::{run_fresh_cases, with_game};
use horizon_client::mobs::{Damage, DamageKind, Mob};
use horizon_core::geometry::Vec3;
use std::sync::Mutex;

static TAKEN: Mutex<Vec<(i32, String, f32)>> = Mutex::new(Vec::new());
static BOAT_FLUIDS: Mutex<Vec<String>> = Mutex::new(Vec::new());

struct Extended;
#[mod_api::horizon_part]
impl mod_api::EntityPart for Extended {
    fn on_damage_taken(
        &self,
        _: &mut dyn mod_api::LevelRandomHost,
        event: &mut mod_api::OnDamageTakenEvent<'_>,
    ) {
        TAKEN.lock().unwrap().push((
            event.entity,
            event.kind.to_owned(),
            event.container.health_damage(),
        ));
    }
    fn can_boat_in_fluid(
        &self,
        _: &dyn mod_api::Host,
        event: &mut mod_api::CanBoatInFluidEvent<'_>,
    ) {
        BOAT_FLUIDS.lock().unwrap().push(event.fluid.to_owned());
        event.can_boat = event.fluid == "minecraft:lava";
    }
}
struct ExtendedMod;
#[mod_api::__subscriptions]
impl mod_api::Hooks for ExtendedMod {
    fn register(&self, r: &mut dyn mod_api::Registrar, _: &mod_api::RegistrationContext) {
        r.entity_part("minecraft:pig", Extended);
        r.entity_part("minecraft:oak_boat", Extended);
    }
}

/// A pig's part is told the hit it took, with its health damage; a cow's hit tells no part.
#[test]
#[ignore = "daily"]
fn an_entity_part_is_told_the_damage_its_type_took() {
    if run_fresh_cases(
        "game::living_boat_extension_parts_tests::an_entity_part_is_told_the_damage_its_type_took",
        "HORIZON_DAMAGE_PART_CHILD",
        &["valid"],
    ) {
        return;
    }
    let mods: mod_api::Mods = vec![mod_api::ModEntry::new("ext", Box::new(ExtendedMod))].into();
    mod_platform::testing::with_mods(mods.clone(), || {
        crate::game::api_values::install_parts(&mods).unwrap();
        with_game(|game| {
            for (id, kind) in [(225001, "minecraft:pig"), (225002, "minecraft:cow")] {
                let kind_def = game.res.mob_types().get(kind).unwrap().clone();
                let mut mob = Mob::new(id, kind_def, Vec3::ZERO, 0.0);
                assert!(mob.damage(
                    damage_level_of!(game),
                    3.0,
                    Damage::of(DamageKind::Generic)
                ));
            }
        });
    });
    assert_eq!(
        *TAKEN.lock().unwrap(),
        [(225001, "minecraft:pig".to_owned(), 3.0)]
    );
}

/// A boat type's part decides which fluids it floats in: this oak boat ignores water and floats
/// on lava; a birch boat, with no part, keeps water.
#[test]
#[ignore = "daily"]
fn a_boat_types_part_decides_the_fluids_it_floats_in() {
    use super::boats::Boat;
    if run_fresh_cases(
        "game::living_boat_extension_parts_tests::a_boat_types_part_decides_the_fluids_it_floats_in",
        "HORIZON_BOAT_PART_CHILD",
        &["valid"],
    ) {
        return;
    }
    let mods: mod_api::Mods = vec![mod_api::ModEntry::new("ext", Box::new(ExtendedMod))].into();
    mod_platform::testing::with_mods(mods.clone(), || {
        crate::game::api_values::install_parts(&mods).unwrap();
        with_game(|game| {
            game.resolve_parts().unwrap();
            game.world
                .chunks
                .insert((0, 0), std::sync::Arc::new(horizon_client::chunk::Chunk::empty(0, 0)));
            let registry = game.pack.assets.registry;
            let water = registry.default_state("minecraft:water").unwrap();
            let lava = registry.default_state("minecraft:lava").unwrap();
            game.world.set(2, 64, 2, water).unwrap();
            game.world.set(4, 64, 4, lava).unwrap();
            let oak = Boat::new(7, "oak".into(), Vec3::new(2.5, 64.0, 2.5), 0.0);
            let birch = Boat::new(8, "birch".into(), Vec3::new(2.5, 64.0, 2.5), 0.0);
            game.boats.push(oak.clone());
            game.boats.push(birch.clone());
            assert!(game.boat_fluid_height_as(&oak, 2, 64, 2).is_none());
            assert!(game.boat_fluid_height_as(&oak, 4, 64, 4).is_some());
            assert!(game.boat_fluid_height_as(&birch, 2, 64, 2).is_some());
            assert!(game.boat_fluid_height_as(&birch, 4, 64, 4).is_none());
        });
    });
    assert_eq!(
        *BOAT_FLUIDS.lock().unwrap(),
        ["minecraft:water", "minecraft:lava"]
    );
}
