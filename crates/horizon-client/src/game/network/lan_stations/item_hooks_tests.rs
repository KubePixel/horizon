#![cfg(test)]
//! Behaviour tests (package `docs/design/mod-api/test-packages/items.md`) for the workstation
//! hooks of a guest's anvil and enchanting table: a test mod listens, a guest's real click packet
//! reaches the menu, and each test asserts what the engine did with the answer.
use super::Game;
use crate::game::{native_guest_turn_tests::with_guests, stations::Kind as StationKind};
use horizon_client::items::ItemStack;
use horizon_protocol::packets::play::{self, Serverbound as S};
use mod_api::{Flow, Hooks, ModEntry, ServerHost};
use std::sync::{Arc, Mutex};

type Heard = Arc<Mutex<Vec<String>>>;

fn with_listener(listener: impl Hooks + 'static, test: impl FnOnce(&mut Game<'_>)) {
    let mods: mod_api::Mods = vec![ModEntry::new("coverage", Box::new(listener))].into();
    mod_platform::testing::with_mods(mods.clone(), || {
        crate::game::api_values::install_parts(&mods).unwrap();
        with_guests(test);
    });
}

fn click(game: &mut Game<'_>, conn: u32, window: i32, slot: i16, input: i32) {
    game.lan_guest_packet(
        conn,
        S::ContainerClick(play::ContainerClick {
            container: window,
            state: 0,
            slot,
            button: 0,
            input,
            changed: Vec::new(),
            carried: None,
        }),
    );
}

/// A chunk with `block` at (8, 64, 8) and guest 12 standing in reach of it: the menu a click
/// finds is `stillValid` (its block, within range).
fn station_block(game: &mut Game<'_>, block: &str) {
    game.world.chunks.insert(
        (0, 0),
        std::sync::Arc::new(horizon_client::chunk::Chunk::empty(0, 0)),
    );
    let id = game.pack.assets.registry.default_state(block).unwrap();
    game.world.set(8, 64, 8, id).unwrap();
    game.lan
        .as_mut()
        .unwrap()
        .hub
        .update_guest(12, |g| g.position = [8.5, 64.0, 9.5])
        .unwrap();
}

fn guest_of<R>(
    game: &Game<'_>,
    conn: u32,
    f: impl FnOnce(&horizon_client::lan::guest::Guest) -> R,
) -> R {
    f(game
        .lan
        .as_ref()
        .unwrap()
        .hub
        .guests
        .iter()
        .find(|g| g.conn == conn)
        .unwrap())
}

fn station_data(game: &Game<'_>, conn: u32) -> Vec<i32> {
    game.lan.as_ref().unwrap().menus[&conn]
        .station
        .as_ref()
        .unwrap()
        .menu
        .data
        .clone()
}

// ------------------------------------------------------------------ enchantment_level_set, prepare_item_enchant

const TABLE: [i32; 3] = [8, 64, 8];

struct EnchantProbe {
    heard: Heard,
    /// Replaces the level the table drew for each row, when set.
    levels: Option<[i32; 3]>,
    /// Replaces the costs `prepare_item_enchant` heard, when set.
    costs: Option<[i32; 3]>,
}
#[mod_api::__subscriptions]
impl Hooks for EnchantProbe {
    fn enchantment_level_set(
        &self,
        _: &mut dyn ServerHost,
        event: &mut mod_api::EnchantmentLevelSetEvent<'_>,
    ) {
        self.heard.lock().unwrap().push(format!(
            "level {:?} player {} row {} power {} drew {}",
            event.pos, event.offer.player, event.offer.row, event.offer.power, event.level
        ));
        if let Some(levels) = self.levels {
            event.level = levels[event.offer.row as usize];
        }
    }
    fn prepare_item_enchant(
        &self,
        _: &mut dyn ServerHost,
        event: &mut mod_api::PrepareItemEnchantEvent<'_>,
    ) {
        self.heard.lock().unwrap().push(format!(
            "prepare {} {} {:?} {:?}",
            event.player, event.name, event.pos, event.costs
        ));
        if let Some(costs) = self.costs {
            *event.costs = costs;
        }
    }
}

/// A guest at an enchanting table with four bookshelves round it, shift-clicking a sword from
/// their hotbar into it: the offers the menu shows (its three cost data slots), and what the
/// probe heard.
fn offers(levels: Option<[i32; 3]>, costs: Option<[i32; 3]>) -> (Vec<i32>, Vec<String>) {
    let heard: Heard = Default::default();
    let mut data = Vec::new();
    let probe = EnchantProbe {
        heard: heard.clone(),
        levels,
        costs,
    };
    with_listener(probe, |game| {
        station_block(game, "minecraft:enchanting_table");
        for (x, y) in [(6, 64), (6, 65), (10, 64), (10, 65)] {
            let id = game
                .pack
                .assets
                .registry
                .default_state("minecraft:bookshelf")
                .unwrap();
            game.world.set(x, y, 8, id).unwrap();
        }
        game.lan
            .as_mut()
            .unwrap()
            .hub
            .update_guest(12, |g| {
                g.inventory[0] = Some(ItemStack::new("minecraft:iron_sword", 1));
                g.selected = 0;
            })
            .unwrap();
        let window = game
            .lan_open_station_at(12, StationKind::Enchanting, TABLE, Vec::new())
            .unwrap()
            .unwrap();
        // Own slots 0..2, then the main inventory, then the hotbar from slot 29.
        click(game, 12, window, 29, 1);
        data = station_data(game, 12)[..3].to_vec();
    });
    let heard = std::mem::take(&mut *heard.lock().unwrap());
    (data, heard)
}

/// `EnchantmentLevelSetEvent`: each row's drawn level is offered to the mods in order with the
/// player, row and power; a listener that changes a level changes the offer the menu shows (a
/// level under `row + 1` offers nothing), and one that leaves it alone changes nothing.
#[test]
#[ignore = "daily"]
fn a_mod_changes_the_level_an_enchanting_table_offers_for_a_row() {
    let (plain, heard) = offers(None, None);
    let rows: Vec<_> = heard.iter().filter(|l| l.starts_with("level")).collect();
    assert_eq!(rows.len(), 3, "{heard:?}");
    for (row, line) in rows.iter().enumerate() {
        assert!(line.contains("[8, 64, 8] player 12"), "{line}");
        assert!(line.contains(&format!("row {row} power 4")), "{line}");
    }
    let drew = |line: &str| -> i32 { line.rsplit(' ').next().unwrap().parse().unwrap() };
    // Left alone, the menu shows the levels the table drew.
    assert_eq!(
        plain,
        [drew(rows[0]), drew(rows[1]), drew(rows[2])],
        "{heard:?}"
    );
    // A mod sets row 2 to thirty and row 1 below the lapis it asks for: nothing is offered there.
    let (changed, _) = offers(Some([plain[0], 1, 30]), None);
    assert_eq!(changed, [plain[0], 0, 30]);
}

/// `prepare_item_enchant`: the three costs go to the mods as calculated, and what they leave is
/// what the menu offers.
#[test]
#[ignore = "daily"]
fn a_mod_changes_the_costs_an_enchanting_table_shows() {
    let (plain, heard) = offers(None, None);
    let prepared: Vec<_> = heard.iter().filter(|l| l.starts_with("prepare")).collect();
    assert_eq!(prepared.len(), 1, "{heard:?}");
    assert!(prepared[0].starts_with("prepare 12 guest12 [8, 64, 8]"));
    assert!(prepared[0].ends_with(&format!("{plain:?}")), "{heard:?}");
    let (changed, _) = offers(None, Some([5, 17, 29]));
    assert_eq!(changed, [5, 17, 29]);
}

// ------------------------------------------------------------------ anvil_craft_pre, anvil_craft_post

struct AnvilProbe {
    heard: Heard,
    cancel: bool,
}
#[mod_api::__subscriptions]
impl Hooks for AnvilProbe {
    fn anvil_craft_pre(
        &self,
        _: &mut dyn ServerHost,
        event: &mut mod_api::AnvilCraftPreEvent<'_>,
    ) -> Flow {
        self.heard.lock().unwrap().push(format!(
            "pre {} {} {:?}",
            event.player, event.name, event.pos
        ));
        if self.cancel {
            Flow::Cancel
        } else {
            Flow::Continue
        }
    }
    fn anvil_craft_post(
        &self,
        _: &mut dyn ServerHost,
        event: &mut mod_api::AnvilCraftPostEvent<'_>,
    ) {
        self.heard.lock().unwrap().push(format!(
            "post {} {} {:?}",
            event.player, event.name, event.pos
        ));
    }
}

/// What a guest with ten levels has after clicking an anvil's result (a worn sword and an
/// ingot): the cursor, the sword's slot, the ingot count and the levels.
type Taken = (Option<ItemStack>, Option<ItemStack>, Option<u32>, i32);

fn take_repair(cancel: bool) -> (Taken, Vec<String>) {
    let heard: Heard = Default::default();
    let mut taken = None;
    with_listener(
        AnvilProbe {
            heard: heard.clone(),
            cancel,
        },
        |game| {
            station_block(game, "minecraft:anvil");
            game.lan
                .as_mut()
                .unwrap()
                .hub
                .update_guest(12, |g| g.xp_level = 10)
                .unwrap();
            let mut sword = ItemStack::new("minecraft:iron_sword", 1);
            sword.damage = 200;
            let window = game
                .lan_open_station_at(
                    12,
                    StationKind::Anvil,
                    [8, 64, 8],
                    vec![Some(sword), Some(ItemStack::new("minecraft:iron_ingot", 1))],
                )
                .unwrap()
                .unwrap();
            click(game, 12, window, 2, 0);
            let (left, ingot) = {
                let menu = &game.lan.as_ref().unwrap().menus[&12]
                    .station
                    .as_ref()
                    .unwrap()
                    .menu;
                (menu.slot(0).cloned(), menu.slot(1).map(|s| s.count))
            };
            taken = Some(guest_of(game, 12, |g| {
                (g.carried.clone(), left, ingot, g.xp_level)
            }));
        },
    );
    let heard = std::mem::take(&mut *heard.lock().unwrap());
    (taken.unwrap(), heard)
}

/// `AnvilCraftEvent.Pre` then `.Post`: a take that the listener lets through repairs the sword
/// into the cursor, spends the ingot and charges levels, and the post hook follows it, once.
#[test]
#[ignore = "daily"]
fn an_anvil_take_is_heard_before_and_after_the_levels_are_charged() {
    let ((carried, left, ingot, levels), heard) = take_repair(false);
    let sword = carried.expect("the repaired sword reached the cursor");
    assert_eq!(&*sword.item, "minecraft:iron_sword");
    assert!(sword.damage < 200, "the sword was repaired");
    assert!(left.is_none() && ingot.is_none(), "the inputs were used up");
    assert!(levels < 10, "the repair cost levels");
    assert_eq!(
        heard,
        [
            "pre 12 guest12 [8, 64, 8]".to_string(),
            "post 12 guest12 [8, 64, 8]".to_string()
        ]
    );
}

/// A listener that cancels `anvil_craft_pre` refuses the take: nothing reaches the cursor, the
/// sword and ingot stay in the anvil, no level is charged, and `anvil_craft_post` is not heard.
#[test]
#[ignore = "daily"]
fn a_mod_cancelling_an_anvil_take_leaves_inputs_levels_and_cursor_alone() {
    let ((carried, left, ingot, levels), heard) = take_repair(true);
    assert!(carried.is_none(), "{carried:?}");
    assert_eq!(left.map(|s| s.damage), Some(200));
    assert_eq!(ingot, Some(1));
    assert_eq!(levels, 10);
    assert_eq!(heard, ["pre 12 guest12 [8, 64, 8]".to_string()]);
}
