#![cfg(test)]
//! `ItemPart::animal_armor_tick` (NeoForge's `IItemExtension.onAnimalArmorTick`).
use super::Game;
use mod_api::{AnimalArmorTickEvent, ItemPart, Registrar, RegistrationContext, ServerHost};
use std::sync::Mutex;

/// The mob types whose armour ticked, in order.
static TICKED: Mutex<Vec<String>> = Mutex::new(Vec::new());

#[derive(Clone)]
struct Armour;

#[mod_api::horizon_part]
impl ItemPart for Armour {
    fn animal_armor_tick(&self, _: &mut dyn ServerHost, event: &mut AnimalArmorTickEvent<'_>) {
        TICKED.lock().unwrap().push(event.kind.to_string());
    }
}

struct Mod;

#[mod_api::__subscriptions]
impl mod_api::Hooks for Mod {
    fn register(&self, r: &mut dyn Registrar, _: &RegistrationContext) {
        let iron = r.item_key("minecraft:iron_horse_armor");
        r.item_part(iron, Armour);
    }
}

#[test]
#[ignore = "daily"]
fn worn_horse_armour_ticks_with_its_mob() {
    crate::game::in_own_process(
        "game::animal_armor_tick_tests::worn_horse_armour_ticks_with_its_mob",
        isolated,
    );
}

fn isolated() {
    use crate::game::native_entity_refs::tests::with_game;
    use horizon_core::nbt::{Compound, Tag};
    let armoured = |item: &str| {
        let mut stack = Compound::new();
        stack.insert("id".into(), Tag::String(item.into()));
        stack.insert("count".into(), Tag::Int(1));
        let mut equipment = Compound::new();
        equipment.insert("body".into(), Tag::Compound(stack));
        let mut nbt = Compound::new();
        nbt.insert("equipment".into(), Tag::Compound(equipment));
        nbt
    };
    let mods: mod_api::Mods = vec![mod_api::ModEntry::new("armour", Box::new(Mod))].into();
    mod_platform::testing::with_mods(mods.clone(), || {
        crate::game::api_values::install_parts(&mods).unwrap();
        with_game(|game: &mut Game<'_>| {
            game.options.dedicated = Some(Vec::new());
            game.world.chunks.insert(
                (0, 0),
                std::sync::Arc::new(horizon_client::chunk::Chunk::empty(0, 0)),
            );
            let dim = game.dim.id();
            game.summon(
                dim,
                "minecraft:horse",
                [0.5, 64.0, 0.5],
                armoured("minecraft:iron_horse_armor"),
            )
            .unwrap();
            // Armour without a part, and a mob without armour, tick nothing.
            game.summon(
                dim,
                "minecraft:horse",
                [3.5, 64.0, 0.5],
                armoured("minecraft:gold_horse_armor"),
            )
            .unwrap();
            game.summon(dim, "minecraft:horse", [6.5, 64.0, 0.5], Compound::new())
                .unwrap();
            game.native_animal_armor_ticks();
            game.native_animal_armor_ticks();
            assert_eq!(*TICKED.lock().unwrap(), vec!["minecraft:horse"; 2]);
        });
    });
}
