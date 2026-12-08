//! A native mod adds a full-bright overlay quad to the stick's item model at bake time, and a
//! dropped stick draws it at full light in the dark while the stick's own quads stay dark.
use super::*;
use horizon_assets::item_model::{NoEnv, StackView};
use horizon_world::native_load_context::DataLoadOrigin;
use mod_api::{
    BakedModelEditError, Direction as ApiDirection, Hooks, ModEntry, ModifyBakedItemModelEvent,
    NewBakedQuad, RegistrationContext,
};
use std::{fs, path::Path};

struct Glow;

#[mod_api::__subscriptions]
impl Hooks for Glow {
    fn modify_baked_item_model(
        &self,
        _: &RegistrationContext,
        event: &mut ModifyBakedItemModelEvent<'_, '_>,
    ) {
        if event.model != "minecraft:item/stick" {
            return;
        }
        let front = event
            .quads
            .quads()
            .find(|quad| quad.facing == ApiDirection::South)
            .unwrap();
        assert_eq!(front.sprite, "minecraft:item/stick");
        assert_eq!(front.light, [0, 0]);
        let overlay = NewBakedQuad {
            sprite: "minecraft:item/stick_e".into(),
            light: [15, 15],
            ..NewBakedQuad::from(front)
        };
        let before = event.quads.quads().len();
        let off_sprite = NewBakedQuad {
            uvs: [[1.5, 0.0]; 4],
            ..overlay.clone()
        };
        assert_eq!(
            event.quads.add(off_sprite),
            Err(BakedModelEditError::InvalidGeometry)
        );
        assert_eq!(event.quads.quads().len(), before);
        event.quads.add(overlay).unwrap();
        let added = event.quads.quads().last().unwrap();
        assert_eq!(added.facing, ApiDirection::South);
        assert_eq!(added.light, [15, 15]);
    }
}

fn stick_pack(root: &Path) {
    let write = |name: &str, data: &str| {
        let path = root.join(name);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, data).unwrap();
    };
    write(
        "items.json",
        r#"{"minecraft:stick":{"minecraft:item_model":"minecraft:stick"}}"#,
    );
    write(
        "assets/minecraft/items/stick.json",
        r#"{"model":{"type":"minecraft:model","model":"minecraft:item/stick"}}"#,
    );
    write(
        "assets/minecraft/models/item/stick.json",
        r#"{"parent":"minecraft:builtin/generated","textures":{"layer0":"minecraft:item/stick"}}"#,
    );
    for sprite in ["stick", "stick_e"] {
        super::glint_tests::png(
            &root.join(format!("assets/minecraft/textures/item/{sprite}.png")),
            16,
            16,
            [120, 90, 40, 255],
        );
    }
}

/// Whether the vertex samples the overlay's (right) half of the test atlas.
fn overlay_vertex(v: &Vertex) -> bool {
    v.uv[0] >= 0.5
}

fn draw_dark(renderer: &ItemRenderer) -> Vec<Vertex> {
    let rect = |u0: f32| Rect {
        u0,
        v0: 0.0,
        u1: u0 + 0.25,
        v1: 1.0,
        w: 16,
        h: 16,
    };
    let sprites = HashMap::from([
        ("item/stick".to_owned(), rect(0.0)),
        ("item/stick_e".to_owned(), rect(0.5)),
    ]);
    let state = renderer.resolve(
        &StackView::new("minecraft:stick", 1),
        DisplayContext::Ground,
        None,
        None,
        7,
        &NoEnv,
    );
    let mut out = Vec::new();
    let mut sink = WorldSink {
        out: &mut out,
        light: 0,
        lights: None,
        glint: None,
        tier: 0,
    };
    state.submit(renderer, &sprites, &NoHost, Mat4::IDENTITY, &mut sink);
    out
}

#[test]
fn a_bake_time_edit_adds_a_full_bright_quad_to_an_item_model() {
    let dir = tempfile::tempdir().unwrap();
    stick_pack(dir.path());
    let load = || {
        let data =
            crate::test_resources::item_data(dir.path(), DataLoadOrigin::ClientPreload).unwrap();
        ItemRenderer::load(&ResourceRoot::directory(dir.path().to_owned()), &data).unwrap()
    };
    let quiet = mod_platform::testing::with_mods(Vec::new().into(), || {
        let renderer = load();
        (
            renderer.bake("minecraft:item/stick").quads.len(),
            draw_dark(&renderer),
        )
    });
    assert!(!quiet.1.is_empty());
    assert!(quiet.1.iter().all(|v| !overlay_vertex(v) && v.light == 0));

    let mods = vec![ModEntry::new("glow", Box::new(Glow))].into();
    mod_platform::testing::with_mods(mods, || {
        let renderer = load();
        let baked = renderer.bake("minecraft:item/stick");
        assert_eq!(baked.quads.len(), quiet.0 + 1);
        let added = baked.quads.last().unwrap();
        assert_eq!(added.material.sprite, "minecraft:item/stick_e");
        assert_eq!(added.light, [15, 15]);

        let drawn = draw_dark(&renderer);
        let (overlay, own): (Vec<&Vertex>, Vec<_>) = drawn.iter().partition(|v| overlay_vertex(v));
        assert_eq!(overlay.len(), 4, "one added quad");
        // Packed block and sky light 15 (`vertex_light(0xFF)`), in a fully dark spot.
        assert!(overlay.iter().all(|v| v.light == 0xF0F0));
        assert_eq!(own.len(), quiet.1.len());
        assert!(own.iter().all(|v| v.light == 0));
    });
}
