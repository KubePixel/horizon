#![cfg(test)]
//! `player_try_pick_item`: a mod's Pick Block for a server player, vanilla's
//! `ServerGamePacketListenerImpl.tryPickItem` on the guest's inventory.
use crate::game::native_guest_turn_tests::with_guests;
use horizon_client::items::ItemStack;

#[test]
#[ignore = "daily"]
fn a_mod_picks_an_item_as_the_players_pick_block_does() {
    with_guests(|game| {
        let stone = ItemStack::new("minecraft:stone", 1);
        let dirt = || Some(ItemStack::new("minecraft:dirt", 5));
        let set = |game: &mut crate::game::Game<'_>, creative: bool| {
            game.lan.as_mut().unwrap().hub.guests.update(0, |g| {
                g.inventory = vec![None; g.inventory.len()];
                g.inventory[0] = dirt();
                g.inventory[1] = dirt();
                g.inventory[20] = Some(ItemStack::new("minecraft:stone", 7));
                g.selected = 0;
                g.game_mode = i32::from(creative);
            });
        };
        let player = game.player(12).unwrap();
        let state = |game: &mut crate::game::Game<'_>| {
            let g = &game.lan.as_ref().unwrap().hub.guests[0];
            (
                g.selected,
                g.inventory[2]
                    .as_ref()
                    .map(|s| (s.item.to_string(), s.count)),
                g.inventory[20].is_some(),
            )
        };
        // pickSlot: the stone in main slot 20 goes to slot 2, the first empty hotbar slot from
        // the selected one, which is selected.
        set(game, false);
        assert!(game.player_try_pick_item(player, &stone));
        assert_eq!(state(game), (2, Some(("minecraft:stone".into(), 7)), false));
        // Now in the hotbar: picking it again only selects it.
        game.lan
            .as_mut()
            .unwrap()
            .hub
            .guests
            .update(0, |g| g.selected = 0);
        assert!(game.player_try_pick_item(player, &stone));
        assert_eq!(state(game).0, 2);
        // A survival player without the item: nothing.
        let glass = ItemStack::new("minecraft:glass", 1);
        assert!(!game.player_try_pick_item(player, &glass));
        // addAndPickItem: a creative player gets it in the first empty hotbar slot.
        set(game, true);
        assert!(game.player_try_pick_item(player, &glass));
        assert_eq!(state(game), (2, Some(("minecraft:glass".into(), 1)), true));
        assert!(!game.player_try_pick_item(player, &ItemStack::new("minecraft:air", 1)));
    });
}
