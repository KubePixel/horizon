//! `extra_worn_stacks`: the stacks a mod says a player wears outside the vanilla slots count for
//! the engine's worn-piece checks: gold for piglins, boots for powder snow, freeze immunity and a
//! mask against a stare.
use super::native_entity_refs::tests::with_game;
use super::native_makes_piglins_neutral_tests::{PLAYER, serving, targets_the_wearer};
use horizon_client::items::ItemStack;
use horizon_core::geometry::Vec3;
use mod_api::{ExtraWornStacksEvent, Hooks, Host};
use std::sync::{
    Mutex,
    atomic::{AtomicU32, Ordering},
};

/// What the accessory mod says the player wears, and how often it was asked.
static WORN: Mutex<Vec<&'static str>> = Mutex::new(Vec::new());
static ASKS: AtomicU32 = AtomicU32::new(0);
/// The entity ids it was asked about.
static ASKED_ABOUT: Mutex<Vec<u32>> = Mutex::new(Vec::new());

struct Accessories;

#[mod_api::__subscriptions]
impl Hooks for Accessories {
    fn extra_worn_stacks(&self, _: &dyn Host, event: &mut ExtraWornStacksEvent<'_>) {
        ASKS.fetch_add(1, Ordering::Relaxed);
        ASKED_ABOUT.lock().unwrap().push(event.entity.id());
        for item in WORN.lock().unwrap().iter() {
            let key = mod_api::__private::item_key(item).unwrap();
            event.stacks.push(mod_api::ItemStack::new(key, 1).unwrap());
        }
    }
}

fn wears(items: &[&'static str]) {
    *WORN.lock().unwrap() = items.to_vec();
}

/// Runs `test` with the accessory mod answering, in a game with a survival host player.
fn with_accessories(test: impl FnOnce(&mut super::Game<'_>)) {
    let mods: mod_api::Mods = vec![mod_api::ModEntry::new("curios", Box::new(Accessories))].into();
    mod_platform::testing::with_mods(mods, || {
        with_game(|game| {
            serving(game, Vec3::new(0.5, 64.0, 0.5));
            game.armor = [None, None, None, None];
            test(game)
        })
    });
}

/// The next tick: the answer kept for the last one is dropped.
fn next_tick(game: &mut super::Game<'_>) {
    game.ticks += 1;
}

/// A mod's gold item among the extra worn stacks is gold armour to a piglin: the view of the
/// player the mobs read says so (`PiglinAi.isWearingSafeArmor`), a calm piglin leaves the wearer
/// alone, and an iron piece doesn't count. Without the mod the same player is a target.
#[test]
#[ignore = "daily"]
fn an_extra_worn_gold_piece_makes_a_piglin_treat_the_player_as_wearing_gold() {
    crate::game::in_own_process(
        "game::native_extra_worn_tests::an_extra_worn_gold_piece_makes_a_piglin_treat_the_player_as_wearing_gold",
        an_extra_worn_gold_piece_makes_a_piglin_treat_the_player_as_wearing_gold_isolated,
    );
}

fn an_extra_worn_gold_piece_makes_a_piglin_treat_the_player_as_wearing_gold_isolated() {
    wears(&["minecraft:golden_helmet"]);
    with_accessories(|game| {
        assert!(game.player_view().unwrap().gold_armor);
        wears(&["minecraft:iron_helmet"]);
        next_tick(game);
        assert!(!game.player_view().unwrap().gold_armor);
    });
    wears(&["minecraft:golden_helmet"]);
    with_accessories(|game| assert!(!targets_the_wearer(game, None, None)));
    // The piglin sim: with nothing worn extra, the calm piglin takes the player as its target.
    wears(&[]);
    with_accessories(|game| assert!(targets_the_wearer(game, None, None)));
    with_game(|game| assert!(targets_the_wearer(game, None, None)));
}

/// Leather boots among the extra worn stacks hold a player on powder snow, wherever they are
/// worn, and the body of a player with none sinks; leather is freeze immune too.
#[test]
#[ignore = "daily"]
fn an_extra_worn_leather_boots_holds_a_player_on_powder_snow() {
    crate::game::in_own_process(
        "game::native_extra_worn_tests::an_extra_worn_leather_boots_holds_a_player_on_powder_snow",
        an_extra_worn_leather_boots_holds_a_player_on_powder_snow_isolated,
    );
}

fn an_extra_worn_leather_boots_holds_a_player_on_powder_snow_isolated() {
    wears(&["minecraft:leather_boots"]);
    with_accessories(|game| {
        assert!(game.feet_walk_on_powder_snow(&[None, None, None, None], PLAYER));
        game.sync_player_body();
        let subject = game.player.as_ref().unwrap().powder_snow_subject();
        assert!(subject.leather_boots);
        // The slot's own boots are still asked first, and iron boots do not count.
        assert!(game.feet_walk_on_powder_snow(
            &[
                None,
                None,
                None,
                Some(ItemStack::new("minecraft:iron_boots", 1))
            ],
            PLAYER
        ));
        wears(&["minecraft:iron_boots"]);
        next_tick(game);
        assert!(!game.feet_walk_on_powder_snow(&[None, None, None, None], PLAYER));
        game.sync_player_body();
        assert!(
            !game
                .player
                .as_ref()
                .unwrap()
                .powder_snow_subject()
                .leather_boots
        );
    });
}

/// A stack of `#freeze_immune_wearables` worn as an accessory stops the player freezing, and a
/// carved pumpkin worn as one hides the player from an enderman's stare.
#[test]
#[ignore = "daily"]
fn extra_worn_pieces_give_freeze_immunity_and_a_gaze_disguise() {
    crate::game::in_own_process(
        "game::native_extra_worn_tests::extra_worn_pieces_give_freeze_immunity_and_a_gaze_disguise",
        extra_worn_pieces_give_freeze_immunity_and_a_gaze_disguise_isolated,
    );
}

fn extra_worn_pieces_give_freeze_immunity_and_a_gaze_disguise_isolated() {
    wears(&["minecraft:leather_helmet"]);
    with_accessories(|game| {
        game.sync_player_body();
        assert!(!game.player.as_ref().unwrap().can_freeze());
        assert_eq!(game.player_view().unwrap().head, None);
        wears(&["minecraft:carved_pumpkin"]);
        next_tick(game);
        game.sync_player_body();
        assert!(game.player.as_ref().unwrap().can_freeze());
        assert_eq!(
            game.player_view().unwrap().head.as_deref(),
            Some("minecraft:carved_pumpkin")
        );
        // A real helmet that is no disguise gives way to the disguise worn elsewhere.
        game.armor[0] = Some(ItemStack::new("minecraft:iron_helmet", 1));
        assert_eq!(
            game.player_view().unwrap().head.as_deref(),
            Some("minecraft:carved_pumpkin")
        );
    });
}

/// The answer is kept for the tick and entity: the checks of one tick ask the mod once, the next
/// tick asks again; with no mod the engine asks nobody.
#[test]
#[ignore = "daily"]
fn the_extra_worn_stacks_are_asked_once_a_tick() {
    crate::game::in_own_process(
        "game::native_extra_worn_tests::the_extra_worn_stacks_are_asked_once_a_tick",
        the_extra_worn_stacks_are_asked_once_a_tick_isolated,
    );
}

fn the_extra_worn_stacks_are_asked_once_a_tick_isolated() {
    wears(&["minecraft:golden_helmet"]);
    ASKS.store(0, Ordering::Relaxed);
    ASKED_ABOUT.lock().unwrap().clear();
    with_accessories(|game| {
        for _ in 0..5 {
            assert!(game.player_view().unwrap().gold_armor);
            assert!(!game.feet_walk_on_powder_snow(&[None, None, None, None], PLAYER));
            assert!(!game.wears_freeze_immune());
        }
        assert_eq!(ASKS.load(Ordering::Relaxed), 1);
        next_tick(game);
        assert!(game.player_view().unwrap().gold_armor);
        assert_eq!(ASKS.load(Ordering::Relaxed), 2);
        assert_eq!(*ASKED_ABOUT.lock().unwrap(), [PLAYER, PLAYER]);
    });
    with_game(|game| {
        serving(game, Vec3::new(0.5, 64.0, 0.5));
        assert!(game.extra_worn(PLAYER).is_empty());
        assert!(!game.player_view().unwrap().gold_armor);
    });
    assert_eq!(ASKS.load(Ordering::Relaxed), 2);
}
