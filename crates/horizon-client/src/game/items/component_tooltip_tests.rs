#![cfg(test)]
//! `item_resource_component_tooltip` (`IDataComponentHolderExtension.addToTooltip`): the lines
//! the engine's own provider of one data component adds to a stack's tooltip.
use crate::game::native_entity_refs::tests::with_client_game;
use horizon_client::items::ItemStack;
use horizon_core::nbt::{Compound, Tag};

#[test]
#[ignore = "daily"]
fn a_components_own_tooltip_lines_are_asked_for_one_stack() {
    with_client_game(|game| {
        let mut stack = ItemStack::new("minecraft:iron_sword", 1);
        let lines = |game: &crate::game::Game<'_>, stack: &ItemStack, id: &str| {
            game.item_resource_component_tooltip(stack, id, false, false)
        };
        // Not carried: nothing to add.
        assert_eq!(lines(game, &stack, "minecraft:unbreakable").map(|l| l.len()), Some(0));
        stack
            .data_mut()
            .set_other("minecraft:unbreakable", Some(Tag::Compound(Compound::new())));
        assert_eq!(lines(game, &stack, "minecraft:unbreakable").map(|l| l.len()), Some(1));
        // The other components' lines are not in it, and an unlisted component has none to ask.
        assert_eq!(lines(game, &stack, "minecraft:bees").map(|l| l.len()), Some(0));
        assert!(lines(game, &stack, "mymod:nothing").is_none());
    });
}
