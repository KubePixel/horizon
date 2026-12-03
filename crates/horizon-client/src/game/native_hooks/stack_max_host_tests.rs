#![cfg(test)]
//! `host.stack_max_damage` and `host.stack_max_stack_size` (NeoForge's `getMaxDamage` and
//! `getMaxStackSize` of a stack): the stack's own component over its item's default.
use crate::game::native_entity_refs::tests::with_game;
use horizon_client::items::ItemStack;
use horizon_core::nbt::Tag;

#[test]
#[ignore = "daily"]
fn a_stacks_own_components_decide_its_max_damage_and_stack_size() {
    with_game(|game| {
        let mut pick = ItemStack::new("minecraft:diamond_pickaxe", 1);
        assert_eq!(game.stack_max_damage(&pick), 1561);
        pick.data_mut()
            .set_other("minecraft:max_damage", Some(Tag::Int(100)));
        assert_eq!(game.stack_max_damage(&pick), 100);
        let mut stick = ItemStack::new("minecraft:stick", 1);
        assert_eq!(game.stack_max_stack_size(&stick), 64);
        stick
            .data_mut()
            .set_other("minecraft:max_stack_size", Some(Tag::Int(16)));
        assert_eq!(game.stack_max_stack_size(&stick), 16);
    });
}
