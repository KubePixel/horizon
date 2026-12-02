#![cfg(test)]
//! A mod drawing an effect's inventory panel icon and text itself (`effect_inventory_icon`,
//! `effect_inventory_text`) is asked where vanilla draws them, into the screen's batch.
use crate::game::native_entity_refs::tests::with_game;
use horizon_client::{effects::EffectInstance, hud::HudBatch};
use mod_api::{
    ClientHost, EffectInventoryIconEvent, EffectInventoryTextEvent, Flow, Hooks, ModEntry,
};
use std::sync::Mutex;

static ASKED: Mutex<Vec<(&'static str, String, i32, i32)>> = Mutex::new(Vec::new());

struct Panels;
#[mod_api::__subscriptions]
impl Hooks for Panels {
    fn effect_inventory_icon(
        &self,
        _: &dyn ClientHost,
        event: &mut EffectInventoryIconEvent<'_>,
    ) -> Flow {
        ASKED
            .lock()
            .unwrap()
            .push(("icon", event.effect.to_owned(), event.x, event.y));
        let (x, y) = (event.x as f32, event.y as f32);
        event.draw.fill([x, y, x + 18.0, y + 18.0], 0xFF20_8040);
        Flow::Cancel
    }
    fn effect_inventory_text(
        &self,
        _: &dyn ClientHost,
        event: &mut EffectInventoryTextEvent<'_>,
    ) -> Flow {
        assert!(event.width > 0);
        ASKED
            .lock()
            .unwrap()
            .push(("text", event.effect.to_owned(), event.x, event.y));
        Flow::Continue
    }
}

#[test]
#[ignore = "daily"]
fn a_mod_draws_its_effects_inventory_panel_parts() {
    let mods = vec![ModEntry::new("panels", Box::new(Panels))];
    mod_platform::testing::with_mods(mods.into(), || {
        with_game(|game| {
            game.potions.effects.list = vec![EffectInstance::new("speed", 1000, 0)];
            let mut batch = HudBatch::new([1708, 960], game.settings.gui_scale_inputs());
            // A window at the left leaves room for full panels on its right.
            game.draw_inventory_effects(&mut batch, (20.0, 40.0), 176);
            let asked = ASKED.lock().unwrap().clone();
            assert_eq!(asked.len(), 2, "{asked:?}");
            let (_, _, icon_x, icon_y) = asked.iter().find(|a| a.0 == "icon").unwrap().clone();
            let (_, id, text_x, text_y) = asked.iter().find(|a| a.0 == "text").unwrap().clone();
            assert_eq!(id, "minecraft:speed");
            // The text starts 25 right of the icon's square, level with it.
            assert_eq!((text_x - icon_x, text_y - icon_y), (25, 0));
            assert!(!batch.vertices.is_empty(), "the mod's fill");
        });
    });
}
