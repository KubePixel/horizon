#![cfg(test)]
//! A mod formats the modifier lines of an attribute in a stack's tooltip
//! (`attribute_modifier_format`): the line, its colour and, advanced, its debug line.
use crate::game::native_entity_refs::tests::with_client_game;
use crate::game::native_hooks::HookedAttributeTooltips;
use horizon_client::item_tooltip::{AttributeTooltipContext, attribute_tooltip};
use horizon_client::items::ItemStack;
use horizon_items::item_data::ModifierRow;
use mod_api::{ClientHost, Hooks, ModEntry};

struct Formatter;
#[mod_api::__subscriptions]
impl Hooks for Formatter {
    fn attribute_modifier_format(
        &self,
        _: &dyn ClientHost,
        event: &mut mod_api::AttributeModifierFormatEvent<'_>,
    ) {
        if event.attribute == "minecraft:luck" {
            *event.line = Some(mod_api::Text::literal("Lucky"));
            *event.color = Some(0xFF_00_00_FF);
            *event.debug = Some(mod_api::Text::literal("lucky debug"));
        }
    }
}

#[test]
#[ignore = "daily"]
fn a_mod_formats_an_attribute_line_in_the_tooltip() {
    let mods: mod_api::Mods = vec![ModEntry::new("formatter", Box::new(Formatter))].into();
    mod_platform::testing::with_mods(mods.clone(), || {
        with_client_game(|game| {
            let stack = ItemStack::new("minecraft:iron_sword", 1);
            let rows = [
                ModifierRow::new("minecraft:luck", "test:a", 2.0, "add_value", "mainhand"),
                ModifierRow::new("minecraft:armor", "test:b", 2.0, "add_value", "mainhand"),
            ];
            let listener = HookedAttributeTooltips::new(game, None);
            let ctx = AttributeTooltipContext {
                player_base: None,
                advanced: true,
                creative: false,
            };
            let (lines, _) = attribute_tooltip(
                &stack, &rows, &ctx, true, &listener, &|_| None, &|_| None,
            );
            let plain: Vec<_> = lines.iter().map(|(t, c)| (t.plain(), *c)).collect();
            assert!(plain.contains(&("Lucky".to_owned(), 0xFF_00_00_FF)));
            assert!(plain.iter().any(|(t, _)| t == "lucky debug"));
            // Another attribute keeps vanilla's wording.
            assert!(plain.iter().any(|(t, _)| t.contains("attribute.modifier.plus.0")));
        });
    });
}
