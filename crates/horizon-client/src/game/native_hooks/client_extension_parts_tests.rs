#![cfg(test)]
//! `RegisterClientExtensionsEvent` as one call: `register_client_extensions` attaches a fluid's
//! and a mob effect's client parts beside an item's and a block's. The fluid part changes the fog
//! only where the camera is in that fluid; the effect part draws the HUD's icon of its effect
//! only, and the effects' inventory panel icon and text; other fluids and effects keep vanilla's.
use crate::game::native_entity_refs::tests::with_game;
use horizon_client::{chunk::Chunk, effects::EffectInstance, hud::HudBatch};
use mod_api::{
    BlockPart, ClientExtensions, ClientHost, Flow, FluidFogColorEvent, FluidPart, FluidRenderFogEvent,
    Hooks, ItemPart, MobEffectHudIconEvent, MobEffectPart, ModEntry, Registrar,
    RegistrationContext,
};
use std::sync::{Arc, Mutex};

static ASKED: Mutex<Vec<String>> = Mutex::new(Vec::new());

struct Brine;
#[mod_api::horizon_part]
impl FluidPart for Brine {
    fn fluid_fog_color(&self, _: &dyn ClientHost, event: &mut FluidFogColorEvent<'_>) {
        assert_eq!(event.fluid, "minecraft:water");
        *event.color = [0.1, 0.2, 0.3];
    }
    fn fluid_render_fog(&self, _: &dyn ClientHost, event: &mut FluidRenderFogEvent<'_>) {
        assert_eq!(event.fluid, "minecraft:water");
        event.fog.environmental_end = 3.0;
    }
}

struct Glow;
#[mod_api::horizon_part]
impl MobEffectPart for Glow {
    fn mob_effect_hud_icon(
        &self,
        _: &dyn ClientHost,
        event: &mut MobEffectHudIconEvent<'_>,
    ) -> Flow {
        ASKED.lock().unwrap().push(event.effect.to_owned());
        let (x, y) = (event.x as f32, event.y as f32);
        event.draw.fill([x, y, x + 18.0, y + 18.0], 0xFF20_8040);
        Flow::Cancel
    }
}

struct Plain;
#[mod_api::horizon_part]
impl ItemPart for Plain {}
#[mod_api::horizon_part]
impl BlockPart for Plain {}

struct Extensions;
#[mod_api::__subscriptions]
impl Hooks for Extensions {
    fn register(&self, r: &mut dyn Registrar, _: &RegistrationContext) {
        let stick = r.item_key("minecraft:stick");
        let glass = r.block_key("minecraft:glass");
        r.register_client_extensions(
            ClientExtensions::new()
                .item(stick, Plain)
                .block(glass, Plain)
                .fluid("minecraft:water", Brine)
                .mob_effect("minecraft:speed", Glow),
        );
    }
}

/// The fluid part's fog applies in water and not in air or lava; the effect part draws speed's
/// HUD icon in place and is not asked for poison's.
#[test]
#[ignore = "daily"]
fn a_fluid_part_and_a_mob_effect_part_act_only_for_their_key() {
    let mods: mod_api::Mods = vec![ModEntry::new("ext", Box::new(Extensions))].into();
    mod_platform::testing::with_mods(mods.clone(), || {
        crate::game::api_values::install_parts(&mods).unwrap();
        with_game(|game| {
            game.world
                .chunks
                .insert((0, 0), Arc::new(Chunk::empty(0, 0)));
            let registry = game.pack.assets.registry;
            let water = registry.default_state("minecraft:water").unwrap();
            let lava = registry.default_state("minecraft:lava").unwrap();
            game.world.set(2, 64, 2, water).unwrap();
            game.world.set(5, 64, 2, lava).unwrap();

            // Fog colour.
            let mut rgb = [0.5; 3];
            game.fluid_fog_color(0.0, [2.5, 64.5, 2.5], &mut rgb);
            assert_eq!(rgb, [0.1, 0.2, 0.3]);
            let mut rgb = [0.5; 3];
            game.fluid_fog_color(0.0, [5.5, 64.5, 2.5], &mut rgb);
            assert_eq!(rgb, [0.5; 3], "lava has no part");
            game.fluid_fog_color(0.0, [8.5, 70.5, 2.5], &mut rgb);
            assert_eq!(rgb, [0.5; 3], "air has none either");
            // Render fog.
            let vanilla = mod_api::client::fog::FogData {
                color: [0.5, 0.5, 0.5, 1.0],
                environmental_start: 0.0,
                environmental_end: 96.0,
                render_distance_start: 0.0,
                render_distance_end: 96.0,
                sky_end: 96.0,
                cloud_end: 96.0,
            };
            let mut fog = vanilla;
            game.fluid_render_fog(0.0, [2.5, 64.5, 2.5], &mut fog);
            assert_eq!(fog.environmental_end, 3.0);
            let mut fog = vanilla;
            game.fluid_render_fog(0.0, [5.5, 64.5, 2.5], &mut fog);
            assert_eq!(fog, vanilla);

            // The HUD icons: speed's is the part's, poison's is vanilla's.
            game.potions.effects.list = vec![
                EffectInstance::new("speed", 1000, 0),
                EffectInstance::new("poison", 1000, 0),
            ];
            let draw = |game: &mut crate::game::Game<'_>| {
                let mut batch = HudBatch::new([320, 240], game.settings.gui_scale_inputs());
                game.draw_effect_icons(&mut batch);
                batch.vertices.len()
            };
            draw(game);
            assert_eq!(*ASKED.lock().unwrap(), ["minecraft:speed"]);
            game.potions.effects.list = vec![EffectInstance::new("poison", 1000, 0)];
            ASKED.lock().unwrap().clear();
            draw(game);
            assert!(ASKED.lock().unwrap().is_empty(), "poison has no part");
        });
    });
}
