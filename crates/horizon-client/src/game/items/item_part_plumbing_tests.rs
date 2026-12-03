#![cfg(test)]
//! Item part answers that reach the engine through deeper plumbing: `item_lifespan`
//! (`getEntityLifespan`), `supports_enchantment`, `default_attribute_modifiers`, and the per-item
//! flags the mobs read (`is_gaze_disguise`, `can_walk_on_powdered_snow`). Each test installs
//! process-wide parts: run alone with the prepared resources (`HORIZON_TEST_RESOURCES`).
use super::*;
use mod_api::{
    AttributeModifier, AttributeOperation, CanWalkOnPowderedSnowEvent,
    DefaultAttributeModifiersEvent, EquipmentSlotGroup, Hooks, Host, IsGazeDisguiseEvent,
    ItemLifespanEvent, ItemPart, ModEntry, Registrar, RegistrationContext,
    SupportsEnchantmentEvent,
};

const SHARPNESS: &str = "minecraft:sharpness";

/// One part answering every question with one value or number.
#[derive(Clone)]
struct Quirk(i32);

#[mod_api::horizon_part]
impl ItemPart for Quirk {
    fn item_lifespan(&self, _: &dyn Host, event: &mut ItemLifespanEvent<'_>) {
        event.lifespan = self.0;
    }
    fn supports_enchantment(&self, _: &dyn Host, event: &mut SupportsEnchantmentEvent<'_>) {
        if event.enchantment == SHARPNESS {
            event.supported = self.0 != 0;
        }
    }
    fn is_gaze_disguise(&self, _: &dyn Host, event: &mut IsGazeDisguiseEvent<'_>) {
        event.disguise = self.0 != 0;
    }
    fn can_walk_on_powdered_snow(&self, _: &dyn Host, event: &mut CanWalkOnPowderedSnowEvent<'_>) {
        event.walks = self.0 != 0;
    }
    fn default_attribute_modifiers(&self, event: &mut DefaultAttributeModifiersEvent<'_>) {
        let id = |text: &str| mod_api::Identifier::parse(text).unwrap();
        event.modifiers.add(
            id("minecraft:luck"),
            AttributeModifier::new(
                id("test:charm"),
                f64::from(self.0),
                AttributeOperation::AddValue,
            ),
            EquipmentSlotGroup::MainHand,
        );
    }
}

struct Mod(Vec<(&'static str, i32)>);

#[mod_api::__subscriptions]
impl Hooks for Mod {
    fn register(&self, r: &mut dyn Registrar, _: &RegistrationContext) {
        for (item, answer) in &self.0 {
            let key = r.item_key(item);
            r.item_part(key, Quirk(*answer));
        }
    }
}

/// Runs `test` on a server game with `parts` (item, answer) installed and resolved.
fn with_parts(parts: &[(&'static str, i32)], test: impl FnOnce(&mut Game<'_>)) {
    crate::game::api_values::install_stack_hooks();
    let mods: mod_api::Mods =
        vec![ModEntry::new("item_quirks", Box::new(Mod(parts.to_vec())))].into();
    mod_platform::testing::with_mods(mods.clone(), || {
        crate::game::api_values::install_parts(&mods).unwrap();
        crate::game::native_entity_refs::tests::with_game(|game| {
            game.options.dedicated = Some(Vec::new());
            game.resolve_parts().unwrap();
            test(game);
            game.clear_world_parts();
        });
    });
}

#[test]
#[ignore = "daily"]
fn a_part_sets_the_despawn_age_of_its_dropped_items() {
    crate::game::in_own_process(
        "game::item_part_plumbing_tests::a_part_sets_the_despawn_age_of_its_dropped_items",
        || {
            with_parts(&[("minecraft:apple", 100)], |game| {
                game.world_root = std::env::temp_dir()
                    .join(format!("horizon-item-lifespan-{}", std::process::id()));
                game.enter_level(crate::game::Dim::Overworld).unwrap();
                game.world.chunks.insert(
                    (0, 0),
                    std::sync::Arc::new(horizon_client::chunk::Chunk::empty(0, 0)),
                );
                for item in ["minecraft:apple", "minecraft:stick"] {
                    game.push_item_entity(
                        ItemStack::new(item, 1),
                        [1.5, 64.0, 1.5],
                        Some([0.0, 0.0, 0.0]),
                        0,
                        None,
                    );
                }
                let ids: Vec<u32> = game.dropped.iter().map(|item| item.id).collect();
                game.ticked_entities_through = *ids.iter().max().unwrap();
                let mut round = game.native_tick_round();
                game.tick_dropped_items(&mut round);
                let lifespan = |game: &Game<'_>, i: usize| {
                    game.dropped
                        .iter()
                        .find(|d| d.id == ids[i])
                        .map(|d| d.lifespan)
                };
                // The apple's part set its despawn age on its first tick; the stick keeps 6000.
                assert_eq!(lifespan(game, 0), Some(100));
                assert_eq!(lifespan(game, 1), Some(6000));
                // At that age the apple is gone, and the stick lives on.
                for item in game.dropped.iter_mut() {
                    item.age = 99;
                }
                let mut round = game.native_tick_round();
                game.tick_dropped_items(&mut round);
                assert_eq!(
                    lifespan(game, 0),
                    None,
                    "the apple despawned at its own age"
                );
                assert_eq!(lifespan(game, 1), Some(6000));
            });
        },
    );
}

#[test]
#[ignore = "daily"]
fn parts_decide_per_item_enchantment_support_and_mob_flags() {
    crate::game::in_own_process(
        "game::item_part_plumbing_tests::parts_decide_per_item_enchantment_support_and_mob_flags",
        || {
            use crate::game::native_entity_refs::tests::with_game;
            let can = |game: &Game<'_>, item: &str| {
                game.stations()
                    .enchantments
                    .can_enchant(game.items(), SHARPNESS, item)
            };
            // Vanilla: a sword takes sharpness, a stick does not; leather boots walk on powder
            // snow; no gaze answer is stored.
            with_game(|game| {
                game.options.dedicated = Some(Vec::new());
                game.resolve_parts().unwrap();
                assert!(can(game, "minecraft:diamond_sword") && !can(game, "minecraft:stick"));
                assert!(horizon_client::item_flags::walks_on_powder_snow(
                    "minecraft:leather_boots"
                ));
                assert!(!horizon_client::item_flags::walks_on_powder_snow(
                    "minecraft:iron_boots"
                ));
            });
            let parts = [
                ("minecraft:stick", 1),
                ("minecraft:diamond_sword", 0),
                ("minecraft:iron_boots", 1),
                ("minecraft:leather_boots", 0),
                ("minecraft:skeleton_skull", 1),
                ("minecraft:carved_pumpkin", 0),
            ];
            with_parts(&parts, |game| {
                assert!(!can(game, "minecraft:diamond_sword") && can(game, "minecraft:stick"));
                assert!(horizon_client::item_flags::walks_on_powder_snow(
                    "minecraft:iron_boots"
                ));
                assert!(!horizon_client::item_flags::walks_on_powder_snow(
                    "minecraft:leather_boots"
                ));
                assert_eq!(
                    horizon_client::item_flags::gaze_disguise("minecraft:skeleton_skull"),
                    Some(true)
                );
                assert_eq!(
                    horizon_client::item_flags::gaze_disguise("minecraft:carved_pumpkin"),
                    Some(false)
                );
                assert_eq!(
                    horizon_client::item_flags::gaze_disguise("minecraft:apple"),
                    None
                );
            });
            // The world's close retired every answer.
            with_game(|game| {
                assert!(!can(game, "minecraft:stick"));
                assert!(horizon_client::item_flags::walks_on_powder_snow(
                    "minecraft:leather_boots"
                ));
                assert_eq!(
                    horizon_client::item_flags::gaze_disguise("minecraft:carved_pumpkin"),
                    None
                );
            });
        },
    );
}

#[test]
#[ignore = "daily"]
fn a_part_edits_the_default_attribute_modifiers_before_the_event() {
    crate::game::in_own_process(
        "game::item_part_plumbing_tests::a_part_edits_the_default_attribute_modifiers_before_the_event",
        || {
            with_parts(&[("minecraft:stick", 3)], |game| {
                let rows = |item: &str| {
                    horizon_client::item_attributes::attribute_modifiers(
                        &ItemStack::new(item, 1),
                        game.items(),
                    )
                    .into_owned()
                };
                let stick = rows("minecraft:stick");
                assert_eq!(stick.len(), 1);
                assert_eq!(
                    (
                        stick[0].attribute.as_str(),
                        stick[0].id.as_str(),
                        stick[0].amount
                    ),
                    ("minecraft:luck", "test:charm", 3.0)
                );
                // An item with no part keeps its own list.
                assert_eq!(rows("minecraft:stone").len(), 0);
                assert!(!rows("minecraft:diamond_sword").is_empty());
            });
        },
    );
}
