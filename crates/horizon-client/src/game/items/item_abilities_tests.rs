#![cfg(test)]
use super::Game;
use super::item_abilities::ability;
use horizon_client::items::ItemStack;
use horizon_client::mobs::Mob;
use horizon_core::geometry::{Direction, Vec3};
use horizon_core::use_animation::UseAnimation;
use mod_api::{CanPerformActionEvent, Hooks, Host, ItemPart, Registrar, RegistrationContext};
use std::sync::Arc;

/// A part of `item` that grants the abilities in `grants` and denies the ones in `denies`.
#[derive(Clone)]
struct Abilities {
    item: &'static str,
    grants: &'static [&'static str],
    denies: &'static [&'static str],
}

#[mod_api::horizon_part]
impl ItemPart for Abilities {
    fn can_perform_action(&self, _: &dyn Host, event: &mut CanPerformActionEvent<'_>) {
        if self.grants.contains(&event.ability) {
            event.can_perform = true;
        } else if self.denies.contains(&event.ability) {
            event.can_perform = false;
        }
    }
}

struct Mod(Vec<Abilities>);

#[mod_api::__subscriptions]
impl Hooks for Mod {
    fn register(&self, r: &mut dyn Registrar, _: &RegistrationContext) {
        for part in &self.0 {
            let key = r.item_key(part.item);
            r.item_part(key, part.clone());
        }
    }
}

/// A serving level with one chunk of air and a pumpkin at (4, 64, 4).
fn field(game: &mut Game<'_>) {
    game.options.dedicated = Some(Vec::new());
    game.native_lifecycle
        .begin_open(mod_api::Authority::IntegratedServer);
    game.world = horizon_client::world::World::new(game.res.facts().air, 1);
    game.world
        .chunks
        .insert((0, 0), Arc::new(horizon_client::chunk::Chunk::empty(0, 0)));
    let pumpkin = game
        .pack
        .assets
        .registry
        .default_state("minecraft:pumpkin")
        .unwrap();
    game.world.set(4, 64, 4, pumpkin).unwrap();
}

fn block_name(game: &Game<'_>, pos: [i32; 3]) -> String {
    let state = game.world.block(pos[0], pos[1], pos[2]);
    game.res.facts().get(state).name.to_string()
}

fn add_sheep(game: &mut Game<'_>, x: f64) -> usize {
    let kind = game.res.mob_types().get("minecraft:sheep").unwrap().clone();
    game.next_entity += 1;
    game.mobs.push(Mob::new(
        game.next_entity,
        kind,
        Vec3::new(x, 64.0, 0.5),
        0.0,
    ));
    game.mobs.len() - 1
}

/// Right click on the sheep at `index` holding `stack`.
fn click_sheep(game: &mut Game<'_>, index: usize, stack: &ItemStack) -> bool {
    game.inventory[game.selected] = Some(stack.clone());
    let id = game.mobs[index].id as i32;
    game.interact_mob(Some(crate::game::InteractTarget {
        id,
        location: [0.0; 3],
    }))
    .unwrap()
}

const SHEARING: &[&str] = &[ability::SHEARS_HARVEST, ability::SHEARS_CARVE];

/// Parts that grant a sword `shield_block`, a stick the shears' two abilities, and take
/// both away from the shears and `shield_block` from the shield.
#[test]
#[ignore = "daily"]
fn parts_grant_and_deny_the_abilities_vanilla_asks_of_an_item() {
    crate::game::in_own_process(
        "game::item_abilities_tests::parts_grant_and_deny_the_abilities_vanilla_asks_of_an_item",
        parts_grant_and_deny_the_abilities_vanilla_asks_of_an_item_isolated,
    );
}

fn parts_grant_and_deny_the_abilities_vanilla_asks_of_an_item_isolated() {
    use crate::game::native_entity_refs::tests::with_game;
    let mods: mod_api::Mods = vec![mod_api::ModEntry::new(
        "abilities",
        Box::new(Mod(vec![
            Abilities {
                item: "minecraft:diamond_sword",
                grants: &[ability::SHIELD_BLOCK],
                denies: &[],
            },
            Abilities {
                item: "minecraft:stick",
                grants: &[ability::SHEARS_CARVE],
                denies: &[],
            },
            Abilities {
                item: "minecraft:arrow",
                grants: &[ability::SHEARS_HARVEST],
                denies: &[ability::SHEARS_CARVE],
            },
            Abilities {
                item: "minecraft:shears",
                grants: &[],
                denies: SHEARING,
            },
            Abilities {
                item: "minecraft:shield",
                grants: &[],
                denies: &[ability::SHIELD_BLOCK],
            },
        ])),
    )]
    .into();
    mod_platform::testing::with_mods(mods.clone(), || {
        crate::game::api_values::install_parts(&mods).unwrap();
        with_game(|game| {
            field(game);
            let sword = ItemStack::new("minecraft:diamond_sword", 1);
            let axe = ItemStack::new("minecraft:diamond_axe", 1);
            let shield = ItemStack::new("minecraft:shield", 1);

            // A sword the part lets block blocks as a bare `blocks_attacks` component does (no
            // block delay, one reduction of everything within 90 degrees), is held up for as
            // long as a shield, and shows the blocking pose.
            let granted = game
                .blocks_attacks(&sword)
                .expect("the part grants blocking");
            let again = game.blocks_attacks(&sword).unwrap();
            assert!(std::ptr::eq(granted.as_ref(), again.as_ref()));
            assert_eq!(granted.delay_seconds, 0.0);
            assert_eq!(granted.reductions.len(), 1);
            assert_eq!(granted.reductions[0].horizontal_angle, 90.0);
            drop(granted);
            assert_eq!(game.use_duration(&sword), 72_000);
            assert_eq!(game.item_use_animation(&sword), UseAnimation::Block);
            // An axe no part is attached to blocks nothing.
            assert!(game.blocks_attacks(&axe).is_none());
            assert_eq!(game.use_duration(&axe), 0);
            assert_eq!(game.item_use_animation(&axe), UseAnimation::None);
            // A shield whose part denies the ability no longer blocks nor is raised.
            assert!(game.blocks_attacks(&shield).is_none());
            assert_eq!(game.use_duration(&shield), 0);
            game.inventory[game.selected] = Some(shield.clone());
            assert!(!game.raise_shield(game.selected));
            game.inventory[game.selected] = Some(sword.clone());
            assert!(game.raise_shield(game.selected));

            // Shears carve a pumpkin only when the ability is not denied: a stick the part lets
            // carve does, and an item no part is attached to never does.
            let carve = |game: &mut Game<'_>, item: &str| {
                let held = ItemStack::new(item, 1);
                let carved = game
                    .use_pumpkin([4, 64, 4], [0, 1, 0], Some(&held))
                    .unwrap();
                (carved, block_name(game, [4, 64, 4]))
            };
            let pumpkin = "minecraft:pumpkin".to_string();
            assert_eq!(carve(game, "minecraft:arrow"), (false, pumpkin.clone()));
            assert_eq!(carve(game, "minecraft:shears"), (false, pumpkin.clone()));
            assert_eq!(carve(game, "minecraft:blaze_rod"), (false, pumpkin));
            assert_eq!(
                carve(game, "minecraft:stick"),
                (true, "minecraft:carved_pumpkin".to_string())
            );

            // A sheep, through a right click: the same.
            let stick = ItemStack::new("minecraft:arrow", 1);
            let shears = ItemStack::new("minecraft:shears", 1);
            let rod = ItemStack::new("minecraft:blaze_rod", 1);
            let sheep = add_sheep(game, 8.5);
            assert!(!click_sheep(game, sheep, &shears));
            assert!(!game.mobs[sheep].extra.sheared);
            assert!(!click_sheep(game, sheep, &rod));
            assert!(!game.mobs[sheep].extra.sheared);
            assert!(click_sheep(game, sheep, &stick));
            assert!(game.mobs[sheep].extra.sheared);

            // A dispenser at (7, 64, 0) facing a sheep at (8, 64, 0): the denied shears and the
            // rod are dropped instead of shearing it, the stick shears it.
            let sheep = add_sheep(game, 8.5);
            for held in [&shears, &rod] {
                game.dispense_item((7, 64, 0), Direction::East, held.clone())
                    .unwrap();
                assert!(!game.mobs[sheep].extra.sheared);
            }
            game.dispense_item((7, 64, 0), Direction::East, stick.clone())
                .unwrap();
            assert!(game.mobs[sheep].extra.sheared);
        });
    });
}

/// With no part attached to any item, vanilla's answers stand: a shield blocks after its
/// quarter second, shears carve, shear and are dispensed as shears, nothing else does.
#[test]
#[ignore = "daily"]
fn without_parts_the_vanilla_item_checks_stand() {
    crate::game::native_entity_refs::tests::with_game(|game| {
        field(game);
        let shield = ItemStack::new("minecraft:shield", 1);
        let granted = game.blocks_attacks(&shield).expect("a shield blocks");
        assert_eq!(granted.delay_seconds, 0.25);
        drop(granted);
        assert_eq!(game.use_duration(&shield), 72_000);
        let sword = ItemStack::new("minecraft:diamond_sword", 1);
        assert!(game.blocks_attacks(&sword).is_none());
        assert_eq!(game.use_duration(&sword), 0);

        let stick = ItemStack::new("minecraft:stick", 1);
        let shears = ItemStack::new("minecraft:shears", 1);
        assert!(
            game.use_pumpkin([4, 64, 4], [0, 1, 0], Some(&stick))
                .is_ok_and(|carved| !carved)
        );
        assert_eq!(block_name(game, [4, 64, 4]), "minecraft:pumpkin");
        assert!(
            game.use_pumpkin([4, 64, 4], [0, 1, 0], Some(&shears))
                .unwrap()
        );
        assert_eq!(block_name(game, [4, 64, 4]), "minecraft:carved_pumpkin");

        let sheep = add_sheep(game, 8.5);
        assert!(!click_sheep(game, sheep, &stick));
        assert!(!game.mobs[sheep].extra.sheared);
        assert!(click_sheep(game, sheep, &shears));
        assert!(game.mobs[sheep].extra.sheared);
        let sheep = add_sheep(game, 8.5);
        game.dispense_item((7, 64, 0), Direction::East, stick)
            .unwrap();
        assert!(!game.mobs[sheep].extra.sheared);
        game.dispense_item((7, 64, 0), Direction::East, shears)
            .unwrap();
        assert!(game.mobs[sheep].extra.sheared);
    });
}

/// A tool action is asked of the tool's item parts (`axe_strip`...): a denial ends it, a grant
/// leaves the block's own answer, and an item without a part keeps vanilla's state.
#[test]
#[ignore = "daily"]
fn tool_actions_are_asked_of_the_item_parts() {
    crate::game::in_own_process(
        "game::item_abilities_tests::tool_actions_are_asked_of_the_item_parts",
        tool_actions_are_asked_of_the_item_parts_isolated,
    );
}

fn tool_actions_are_asked_of_the_item_parts_isolated() {
    use crate::game::native_entity_refs::tests::with_game;
    let mods: mod_api::Mods = vec![mod_api::ModEntry::new(
        "abilities",
        Box::new(Mod(vec![
            Abilities {
                item: "minecraft:iron_axe",
                grants: &[],
                denies: &["axe_strip"],
            },
            Abilities {
                item: "minecraft:iron_hoe",
                grants: &["hoe_till"],
                denies: &["shovel_flatten"],
            },
        ])),
    )]
    .into();
    mod_platform::testing::with_mods(mods.clone(), || {
        crate::game::api_values::install_parts(&mods).unwrap();
        with_game(|game| {
            field(game);
            let block = game.world.block(4, 64, 4);
            let vanilla = Some(block);
            let ask = |game: &Game<'_>, item: &str, ability, state| {
                let tool = mod_api::ToolUse::from(mod_api::__private::built::ToolUse {
                    player: None,
                    hand: mod_api::Hand::Main,
                    pos: [4, 64, 4],
                    face: [0, 1, 0],
                    click: [4.5, 65.0, 4.5],
                    ability,
                    simulated: true,
                });
                let (mut state, mut cancel) = (state, false);
                game.mod_tool_modification(
                    &ItemStack::new(item, 1),
                    block,
                    &tool,
                    &mut state,
                    &mut cancel,
                );
                state
            };
            use mod_api::ToolAbility::*;
            assert_eq!(ask(game, "minecraft:iron_axe", AxeStrip, vanilla), None);
            assert_eq!(ask(game, "minecraft:iron_axe", AxeScrape, vanilla), vanilla);
            assert_eq!(ask(game, "minecraft:diamond_axe", AxeStrip, vanilla), vanilla);
            assert_eq!(ask(game, "minecraft:iron_hoe", HoeTill, vanilla), vanilla);
            assert_eq!(ask(game, "minecraft:iron_hoe", ShovelFlatten, vanilla), None);
        });
    });
}

/// The engine's own actions ask the item parts: each ability a part denies stops the action of
/// the vanilla item, each one it grants lets another item do it, and an item with no part keeps
/// its vanilla answer. Sweep, spyglass, rod, trident, brush and the shears' wear and trim.
#[test]
#[ignore = "daily"]
fn engine_actions_are_asked_of_the_item_parts() {
    crate::game::in_own_process(
        "game::item_abilities_tests::engine_actions_are_asked_of_the_item_parts",
        engine_actions_are_asked_of_the_item_parts_isolated,
    );
}

fn engine_actions_are_asked_of_the_item_parts_isolated() {
    use crate::game::native_entity_refs::tests::with_game;
    let mods: mod_api::Mods = vec![mod_api::ModEntry::new(
        "abilities",
        Box::new(Mod(vec![
            Abilities {
                item: "minecraft:stick",
                grants: &[
                    ability::SWORD_SWEEP,
                    ability::SPYGLASS_SCOPE,
                    ability::FISHING_ROD_CAST,
                    ability::BRUSH_BRUSH,
                    ability::SHEARS_TRIM,
                ],
                denies: &[],
            },
            // A damageable item: an item that cannot take one more use never throws.
            Abilities {
                item: "minecraft:iron_pickaxe",
                grants: &[ability::TRIDENT_THROW],
                denies: &[],
            },
            Abilities {
                item: "minecraft:diamond_sword",
                grants: &[],
                denies: &[ability::SWORD_SWEEP],
            },
            Abilities {
                item: "minecraft:spyglass",
                grants: &[],
                denies: &[ability::SPYGLASS_SCOPE],
            },
            Abilities {
                item: "minecraft:fishing_rod",
                grants: &[],
                denies: &[ability::FISHING_ROD_CAST],
            },
            Abilities {
                item: "minecraft:trident",
                grants: &[],
                denies: &[ability::TRIDENT_THROW],
            },
            Abilities {
                item: "minecraft:brush",
                grants: &[],
                denies: &[ability::BRUSH_BRUSH],
            },
            Abilities {
                item: "minecraft:shears",
                grants: &[],
                denies: &[ability::SHEARS_TRIM],
            },
        ])),
    )]
    .into();
    mod_platform::testing::with_mods(mods.clone(), || {
        crate::game::api_values::install_parts(&mods).unwrap();
        with_game(|game| {
            field(game);
            let item = |name: &str| ItemStack::new(name, 1);

            // Sweep attack: the swords tag is the default, the part overrides either way.
            game.player = Some(
                horizon_client::motion::PlayerMotion::new(game.motion, Vec3::new(0.5, 64.0, 0.5))
                    .unwrap(),
            );
            game.player.as_mut().unwrap().ground.on_ground = true;
            game.player.as_mut().unwrap().speed = 0.1;
            let sweeps = |game: &mut Game<'_>, name: &str| {
                game.inventory[game.selected] = Some(item(name));
                game.sweep_decision(1.0, false, "minecraft:zombie")
            };
            assert!(!sweeps(game, "minecraft:diamond_sword"), "denied");
            assert!(sweeps(game, "minecraft:stick"), "granted");
            assert!(!sweeps(game, "minecraft:diamond_axe"), "no part, not a sword");
            assert!(sweeps(game, "minecraft:iron_sword"), "no part, a sword");

            // Spyglass: the use of a held stack scopes when its ability says so.
            let scopes = |game: &mut Game<'_>, name: &str| {
                game.inventory[game.selected] = Some(item(name));
                game.using = Some((game.selected, 10));
                let scoping = game.scoping();
                game.using = None;
                scoping
            };
            assert!(!scopes(game, "minecraft:spyglass"), "denied");
            assert!(scopes(game, "minecraft:stick"), "granted");
            assert!(!scopes(game, "minecraft:bow"), "no part");

            // Rod, trident, brush: the actions that start on a click.
            assert!(!game.use_fishing_rod(&item("minecraft:fishing_rod")));
            assert!(!game.use_trident(&item("minecraft:trident")));
            assert!(game.use_trident(&item("minecraft:iron_pickaxe")));
            assert!(!game.stack_brushes(&item("minecraft:brush")));
            assert!(game.stack_brushes(&item("minecraft:stick")));
            assert!(!game.stack_brushes(&item("minecraft:arrow")));

            // Shears crop a growing plant's head unless `shears_trim` is denied.
            let kelp = game
                .pack
                .assets
                .registry
                .default_state("minecraft:kelp")
                .unwrap();
            game.world.set(4, 64, 4, kelp).unwrap();
            assert!(!game.shears_crop([4, 64, 4], &item("minecraft:shears")).unwrap());
            assert!(game.shears_crop([4, 64, 4], &item("minecraft:stick")).unwrap());
        });
    });
}
