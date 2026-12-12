//! Mod HUD layers in a real game: where `register_gui_layers` puts them among vanilla's layers
//! as the HUD pass draws, and another mod hiding one as it hides a vanilla layer.
use super::{
    execution_role::ExecutionRole,
    mods,
    native_entity_refs::tests::{run_fresh_cases, with_client_game},
};
use horizon_client::hud::HudBatch;
use mod_api::{
    ClientHost, Flow, GuiLayer, GuiLayerDrawEvent, GuiLayerPlacement, GuiLayerPostEvent,
    GuiLayerPreEvent, Hooks, ModEntry, RegisterGuiLayersEvent,
};
use std::sync::Mutex;

/// What the HUD pass did, in order: `pre <id>`, `draw <id>`, `post <id>`, and `vanilla <id>`
/// for a vanilla layer's own drawing.
static LOG: Mutex<Vec<String>> = Mutex::new(Vec::new());

fn log(entry: String) {
    LOG.lock().unwrap().push(entry);
}

/// Registers its layers around the hotbar and above everything, and draws them.
struct Compass;
#[mod_api::__subscriptions]
impl Hooks for Compass {
    fn register_gui_layers(
        &self,
        _: &mod_api::RegistrationContext,
        event: &mut RegisterGuiLayersEvent<'_>,
    ) {
        use GuiLayerPlacement::*;
        for (id, placement) in [
            (
                "compass:under_crosshair",
                Below("minecraft:crosshair".into()),
            ),
            ("compass:bar", Above("minecraft:hotbar".into())),
            ("compass:top", AboveAll),
        ] {
            event.layers.push(GuiLayer {
                id: id.into(),
                placement,
            });
        }
    }
    fn gui_layer_pre(&self, _: &dyn ClientHost, event: &mut GuiLayerPreEvent<'_>) -> Flow {
        log(format!("pre {}", event.layer));
        Flow::Continue
    }
    fn gui_layer_draw(&self, _: &dyn ClientHost, event: &mut GuiLayerDrawEvent<'_>) {
        if event.layer.starts_with("compass:") {
            log(format!("draw {}", event.layer));
        }
    }
    fn gui_layer_post(&self, _: &dyn ClientHost, event: &mut GuiLayerPostEvent<'_>) {
        log(format!("post {}", event.layer));
    }
}

/// Hides the compass's bar, as it would hide a vanilla layer.
struct Hider;
#[mod_api::__subscriptions]
impl Hooks for Hider {
    fn gui_layer_pre(&self, _: &dyn ClientHost, event: &mut GuiLayerPreEvent<'_>) -> Flow {
        if event.layer == "compass:bar" {
            Flow::Cancel
        } else {
            Flow::Continue
        }
    }
}

/// One vanilla layer through `gui_layer`, as the HUD pass draws it.
fn vanilla(game: &mut super::Game<'_>, batch: &mut HudBatch, id: &'static str) {
    game.gui_layer(id, batch, |_, _| log(format!("vanilla {id}")));
}

fn take() -> Vec<String> {
    std::mem::take(&mut *LOG.lock().unwrap())
}

#[test]
#[ignore = "daily"]
fn mod_layers_draw_in_their_place_and_hide_like_vanilla_layers() {
    // The layer order is kept once per process.
    if run_fresh_cases(
        "game::gui_layer_tests::mod_layers_draw_in_their_place_and_hide_like_vanilla_layers",
        "HORIZON_GUI_LAYER_FIXTURE",
        &["run"],
    ) {
        return;
    }
    with_client_game(|game| {
        mod_platform::__private::install(
            vec![
                ModEntry::new("compass", Box::new(Compass)),
                ModEntry::new("hider", Box::new(Hider)),
            ]
            .into(),
        );
        mods::register_gui_layers(ExecutionRole::Client);
        let mut batch = HudBatch::new([320, 240], game.settings.gui_scale_inputs());

        // A frame where the crosshair is not drawn (third person): the layer under it still
        // draws, before the hotbar. The bar is hidden by the other mod, so it is not drawn,
        // but its `post` still fires, as a vanilla layer's does.
        game.hud_layer_next = Some(0);
        vanilla(game, &mut batch, "minecraft:hotbar");
        vanilla(game, &mut batch, "minecraft:effects");
        vanilla(game, &mut batch, "minecraft:chat");
        game.draw_mod_gui_layers(None, &mut batch);
        game.hud_layer_next = None;
        assert_eq!(
            take(),
            [
                "pre compass:under_crosshair",
                "draw compass:under_crosshair",
                "post compass:under_crosshair",
                "pre minecraft:hotbar",
                "vanilla minecraft:hotbar",
                "post minecraft:hotbar",
                "pre compass:bar",
                "post compass:bar",
                "pre minecraft:effects",
                "vanilla minecraft:effects",
                "post minecraft:effects",
                "pre minecraft:chat",
                "vanilla minecraft:chat",
                "post minecraft:chat",
                "pre compass:top",
                "draw compass:top",
                "post compass:top",
            ]
        );

        // With the HUD hidden (F1), vanilla's sleep overlay still draws, and no mod layer.
        vanilla(game, &mut batch, "minecraft:sleep_overlay");
        game.draw_mod_gui_layers(None, &mut batch);
        assert_eq!(
            take(),
            [
                "pre minecraft:sleep_overlay",
                "vanilla minecraft:sleep_overlay",
                "post minecraft:sleep_overlay",
            ]
        );
    });
}

/// The layers `Cinematic` was asked about, and whether it hides the camera overlays and F3.
static CINEMATIC: Mutex<(bool, Vec<String>)> = Mutex::new((false, Vec::new()));

/// Hides the camera overlays and the debug screen while asked to, as a cinematic camera does.
struct Cinematic;
#[mod_api::__subscriptions]
impl Hooks for Cinematic {
    fn gui_layer_pre(&self, _: &dyn ClientHost, event: &mut GuiLayerPreEvent<'_>) -> Flow {
        let mut state = CINEMATIC.lock().unwrap();
        state.1.push(event.layer.to_string());
        let hide = state.0
            && matches!(
                &*event.layer,
                "minecraft:camera_overlays" | "minecraft:debug_overlay"
            );
        if hide { Flow::Cancel } else { Flow::Continue }
    }
}

/// `Hud.extractCameraOverlays` (here powder snow's outline) is the `minecraft:camera_overlays`
/// layer, asked first; F3's screen is `minecraft:debug_overlay`. Hiding them drops their quads.
#[test]
#[ignore = "daily"]
fn a_mod_hides_the_camera_overlays_and_the_debug_screen_as_layers() {
    use horizon_client::{chunk::Chunk, motion::PlayerMotion};
    use horizon_core::geometry::Vec3;
    with_client_game(|game| {
        mod_platform::__private::install(
            vec![ModEntry::new("cinematic", Box::new(Cinematic))].into(),
        );
        game.world.chunks.insert(
            (0, 0),
            std::sync::Arc::new(Chunk::with_layout(0, 0, game.world.layout())),
        );
        let mut player = PlayerMotion::new(game.motion, Vec3::ZERO).unwrap();
        player.position = Vec3::new(0.5, 64.0, 0.5);
        player.ticks_frozen = 140;
        game.player = Some(player);
        game.screen = super::Screen::Playing;
        let frame = |game: &mut super::Game<'_>, hide: bool| {
            CINEMATIC.lock().unwrap().0 = hide;
            game.hud_layers([854, 480]);
            let projection = horizon_client::camera::hand_projection(70.0, 854.0, 480.0, 1000.0);
            let quads = game.screen_quads(1.0, [854, 480], 1.0, projection).len();
            game.debug = true;
            let mut batch = HudBatch::new([854, 480], game.settings.gui_scale_inputs());
            game.draw_debug_overlay(&mut batch, [854, 480]);
            game.debug = false;
            (quads, batch.vertices.len())
        };
        let (shown, debug_shown) = frame(game, false);
        let asked = std::mem::take(&mut CINEMATIC.lock().unwrap().1);
        assert_eq!(
            asked.first().map(String::as_str),
            Some("minecraft:camera_overlays")
        );
        assert_eq!(
            asked.last().map(String::as_str),
            Some("minecraft:debug_overlay")
        );
        let (hidden, debug_hidden) = frame(game, true);
        assert!(
            hidden < shown,
            "the vignette and powder snow outline are gone"
        );
        assert!(debug_shown > 0);
        assert_eq!(debug_hidden, 0);
    });
}
