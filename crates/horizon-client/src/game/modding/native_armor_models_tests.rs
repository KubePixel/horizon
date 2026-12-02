//! `armor_model_submit` (`IClientItemExtensions.getHumanoidArmorModel`): another player wearing an
//! iron helmet whose item has a part drawing its own model gets that model's geometry in place of
//! the equipment-asset layer; other armour is untouched.
use super::Game;
use horizon_client::{items::ItemStack, mesher::Vertex, mobs::Mob};
use mod_api::{ArmorModelSubmitEvent, ClientHost, Hooks, ItemPart, Registrar, RegistrationContext};
use std::sync::atomic::{AtomicU32, Ordering};

static CALLS: AtomicU32 = AtomicU32::new(0);

struct Crown;
#[mod_api::horizon_part]
impl ItemPart for Crown {
    fn armor_model_submit(&self, _: &dyn ClientHost, event: &mut ArmorModelSubmitEvent<'_>) {
        CALLS.fetch_add(1, Ordering::Relaxed);
        assert_eq!(event.slot, mod_api::EquipmentRenderSlot::Head);
        let face = Some(mod_api::CubeFace::new("block/gold_block"));
        event
            .draw
            .cube([-4.0, 32.0, -4.0], [4.0, 40.0, 4.0], [face; 6], 0xFF_FFFF);
    }
}

struct Parts;
#[mod_api::__subscriptions]
impl Hooks for Parts {
    fn register(&self, r: &mut dyn Registrar, _: &RegistrationContext) {
        let key = r.item_key("minecraft:iron_helmet");
        r.item_part(key, Crown);
    }
}

const CAMERA: glam::DVec3 = glam::DVec3::new(0.5, 64.0, -4.5);

#[test]
#[ignore = "daily"]
fn a_part_draws_its_own_armor_model_in_place_of_the_equipment_layer() {
    use horizon_items::equipment::{CHEST, HEAD};
    let mods: mod_api::Mods = vec![mod_api::ModEntry::new("crown", Box::new(Parts))].into();
    mod_platform::testing::with_mods(mods.clone(), || {
        crate::game::api_values::install_parts(&mods).unwrap();
        super::native_entity_refs::tests::with_client_game(|game: &mut Game<'_>| {
            game.mobs.clear();
            let kind = game.res.player_type().clone().unwrap();
            let at = horizon_core::geometry::Vec3::new(0.5, 64.0, 0.5);
            game.mobs.push(Mob::new(91, kind, at, 0.0));
            let frame = |game: &mut Game<'_>, head: Option<&str>, chest: Option<&str>| {
                let player = &mut game.mobs[0];
                let stack = |i: Option<&str>| i.map(|i| ItemStack::new(i, 1));
                player.extra.equipment.set(HEAD, stack(head));
                player.extra.equipment.set(CHEST, stack(chest));
                game.prepare_entity_culling(glam::DVec3::ZERO);
                let mut out: Vec<Vertex> = Vec::new();
                game.mob_geometry(CAMERA, 1.0, &mut out);
                out.len()
            };
            let bare = frame(game, None, None);
            let chest = frame(game, None, Some("minecraft:iron_chestplate"));
            assert!(chest > bare, "armour without a part draws its layer");
            CALLS.store(0, Ordering::Relaxed);
            // The helmet's part draws a 24-vertex cube and no equipment layer: bare plus the cube.
            assert_eq!(frame(game, Some("minecraft:iron_helmet"), None), bare + 24);
            assert_eq!(CALLS.load(Ordering::Relaxed), 1);
            // Other armour beside it keeps its own layer, drawn as before.
            assert_eq!(
                frame(
                    game,
                    Some("minecraft:iron_helmet"),
                    Some("minecraft:iron_chestplate")
                ),
                chest + 24
            );
        });
    });
}
