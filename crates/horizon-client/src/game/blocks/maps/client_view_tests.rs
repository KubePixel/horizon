//! `ClientHost::map_colors` and the `map_texture_pixels` hook (`MapRenderer.MapInstance.data` and
//! `updateTexture`), through the mod API.
use super::MapData;
use mod_api::{Hooks, prelude::ClientViewClientHost};
use std::sync::{Arc, Mutex};

/// Rewrites the first pixel of every map and records what it was told.
#[derive(Clone, Default)]
struct Tint(Arc<Mutex<Vec<(i32, usize, usize)>>>);
#[mod_api::__subscriptions]
impl Hooks for Tint {
    fn map_texture_pixels(
        &self,
        _: &dyn mod_api::ClientHost,
        event: &mut mod_api::MapTexturePixelsEvent<'_>,
    ) {
        self.0
            .lock()
            .unwrap()
            .push((event.id, event.colors.len(), event.rgba.len()));
        event.rgba[0] = 0xFF12_3456;
    }
}

fn with_tint(tint: Tint, test: impl FnOnce(&mut crate::game::Game<'_>)) {
    let mods: mod_api::Mods = vec![mod_api::ModEntry::new("maps_probe", Box::new(tint))].into();
    crate::game::api_values::install_parts(&mods).unwrap();
    mod_platform::testing::with_mods(mods, || {
        crate::game::native_entity_refs::tests::with_client_game(test)
    });
}

/// A mod reads the colour bytes of a map the client has, and rewrites the pixels the game works
/// out from them before the upload.
#[test]
#[ignore = "daily"]
fn a_mod_reads_map_colours_and_rewrites_the_texture_pixels() {
    let tint = Tint::default();
    let heard = tint.0.clone();
    with_tint(tint, |game| {
        let colors: Vec<u8> = (0..16384).map(|i| (i % 200) as u8 + 4).collect();
        let mut map = MapData::fresh(0.0, 0.0, 0, "minecraft:overworld");
        map.paint(&colors);
        game.maps.data.insert(7, map);
        assert_eq!(
            ClientViewClientHost::map_colors(game, 7),
            Some(colors.clone())
        );
        assert_eq!(ClientViewClientHost::map_colors(game, 8_000_001), None);
        // Colour 4 is the first base colour, shade 0 of 4: its pixel is not the mod's.
        let pixels = game.map_texture_rgba(7, &colors);
        assert_eq!(pixels.len(), 16384 * 4);
        assert_eq!(pixels[..4], [0x12, 0x34, 0x56, 0xFF]);
        assert_eq!(*heard.lock().unwrap(), [(7, 16384, 16384)]);
        assert_ne!(pixels[4..8], [0x12, 0x34, 0x56, 0xFF]);
    });
}
