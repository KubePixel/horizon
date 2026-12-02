#![cfg(test)]
//! A stick whose part answers the spyglass's use animation scopes as a spyglass does, and its
//! `scope_overlay_texture` draws its own scope; a plain item used does not scope.
use horizon_client::items::ItemStack;
use horizon_core::use_animation::UseAnimation;
use mod_api::{
    ClientHost, Hooks, Identifier, ItemPart, Registrar, RegistrationContext,
    ScopeOverlayTextureEvent, UseAnimationEvent,
};

struct Scope;
#[mod_api::horizon_part]
impl ItemPart for Scope {
    fn use_animation(&self, _: &dyn ClientHost, event: &mut UseAnimationEvent<'_>) {
        *event.animation = mod_api::UseAnimation::Spyglass;
    }
    fn scope_overlay_texture(&self, _: &dyn ClientHost, event: &mut ScopeOverlayTextureEvent<'_>) {
        assert_eq!(event.texture.to_string(), "minecraft:misc/spyglass_scope");
        *event.texture = Identifier::parse("scopes:misc/sniper").unwrap();
    }
}

struct Parts;
#[mod_api::__subscriptions]
impl Hooks for Parts {
    fn register(&self, r: &mut dyn Registrar, _: &RegistrationContext) {
        let key = r.item_key("minecraft:stick");
        r.item_part(key, Scope);
    }
}

#[test]
#[ignore = "daily"]
fn a_mod_item_with_the_spyglass_animation_scopes_with_its_own_texture() {
    let mods: mod_api::Mods = vec![mod_api::ModEntry::new("scopes", Box::new(Parts))].into();
    mod_platform::testing::with_mods(mods.clone(), || {
        crate::game::api_values::install_parts(&mods).unwrap();
        crate::game::native_entity_refs::tests::with_game(|game| {
            game.inventory[0] = Some(ItemStack::new("minecraft:stone", 1));
            game.inventory[1] = Some(ItemStack::new("minecraft:stick", 1));
            game.using = Some((0, 0));
            assert!(!game.scoping(), "stone has no spyglass animation");
            game.using = Some((1, 0));
            let stick = game.inventory[1].clone().unwrap();
            assert_eq!(game.item_use_animation(&stick), UseAnimation::Spyglass);
            assert!(game.scoping());
            // An answer the atlas lacks keeps vanilla's scope.
            assert_eq!(game.scope_overlay_texture(), "misc/spyglass_scope");
            game.gui.atlas.sprites.insert(
                "scopes:misc/sniper".into(),
                horizon_client::hud::Rect {
                    u0: 0.0,
                    v0: 0.0,
                    u1: 1.0,
                    v1: 1.0,
                    w: 256,
                    h: 256,
                },
            );
            assert_eq!(game.scope_overlay_texture(), "scopes:misc/sniper");
        });
    });
}
