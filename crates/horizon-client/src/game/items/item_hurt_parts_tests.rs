#![cfg(test)]
//! `ItemPart::can_be_hurt_by` (NeoForge's `IItemExtension.canBeHurtBy`).
use super::Game;
use crate::game::native_components;
use horizon_client::items::ItemStack;
use mod_api::{CanBeHurtByEvent, Hooks, Host, ItemPart, Registrar, RegistrationContext};

/// Makes the item immune to lava (`true`) or takes a lava immunity away (`false`).
#[derive(Clone)]
struct LavaProof(bool);

#[mod_api::horizon_part]
impl ItemPart for LavaProof {
    fn can_be_hurt_by(&self, _: &dyn Host, event: &mut CanBeHurtByEvent<'_>) {
        if event.damage_type == "minecraft:lava" {
            event.hurt = !self.0;
        }
    }
}

struct Mod;

#[mod_api::__subscriptions]
impl Hooks for Mod {
    fn register(&self, r: &mut dyn Registrar, _: &RegistrationContext) {
        let stick = r.item_key("minecraft:stick");
        r.item_part(stick, LavaProof(true));
        let ingot = r.item_key("minecraft:netherite_ingot");
        r.item_part(ingot, LavaProof(false));
    }
}

#[test]
#[ignore = "daily"]
fn item_parts_decide_which_damage_hurts_a_stack() {
    crate::game::in_own_process(
        "game::item_hurt_parts_tests::item_parts_decide_which_damage_hurts_a_stack",
        isolated,
    );
}

fn isolated() {
    use crate::game::native_entity_refs::tests::with_game;
    let stick = ItemStack::new("minecraft:stick", 1);
    let ingot = ItemStack::new("minecraft:netherite_ingot", 1);
    with_game(|game: &mut Game<'_>| {
        assert_eq!(game.stack_can_be_hurt_by(&stick, "minecraft:lava"), Some(true));
        assert_eq!(game.stack_can_be_hurt_by(&ingot, "minecraft:lava"), Some(false));
    });
    let mods: mod_api::Mods = vec![mod_api::ModEntry::new("lava", Box::new(Mod))].into();
    mod_platform::testing::with_mods(mods.clone(), || {
        crate::game::api_values::install_parts(&mods).unwrap();
        with_game(|game: &mut Game<'_>| {
            assert_eq!(game.stack_can_be_hurt_by(&stick, "minecraft:lava"), Some(false));
            assert_eq!(game.stack_can_be_hurt_by(&stick, "minecraft:cactus"), Some(true));
            assert_eq!(game.stack_can_be_hurt_by(&ingot, "minecraft:lava"), Some(true));
            // The dropped item tick reads the answers asked before it borrows the world.
            let environment = native_components::ITEM_ENVIRONMENT_DAMAGE
                .map(|damage| game.stack_can_be_hurt_by(&stick, damage).unwrap_or(true));
            let resolve = native_components::item_damage_resolver(
                &game.pack.item_renderer.models,
                &game.health_resources.damage,
                environment,
            );
            assert!(!resolve(&stick, "minecraft:lava"));
            assert!(resolve(&stick, "minecraft:on_fire"));
        });
    });
}
