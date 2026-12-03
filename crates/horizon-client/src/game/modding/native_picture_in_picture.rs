//! GUI picture-in-picture elements a mod draws (`native_register_picture_in_picture_renderers`,
//! NeoForge's `RegisterPictureInPictureRenderersEvent`): the types are kept once at start; a screen's
//! `DrawContext::picture_in_picture` asks the mods for the element's geometry in a world draw
//! context of its own and hands it to the HUD, which draws it into a pooled off-screen texture
//! (`horizon_client_render::hud::pip`) and shows the texture at the rectangle.
use super::Game;
use glam::{Mat4, Vec3, Vec4};
use horizon_client::{
    hud::{HudBatch, pip::PipDraw},
    world_geometry::WorldGeometry,
};
use mod_api::{
    Identifier, MAX_PICTURE_IN_PICTURE_SIDE, PictureInPictureElement, PictureInPictureError,
};
use std::{
    cell::RefCell,
    sync::{
        PoisonError, RwLock,
        atomic::{AtomicBool, Ordering},
    },
};

/// The registered element type ids.
static TYPES: RwLock<Vec<String>> = RwLock::new(Vec::new());
/// Whether any type is registered: the one load a refused call costs when no mod registers one.
static ANY: AtomicBool = AtomicBool::new(false);

thread_local! {
    /// The draw context's storage, reserved once and reused by every element.
    static SCRATCH: RefCell<Option<WorldGeometry>> = const { RefCell::new(None) };
}

/// Keep the mods' element types, replacing the earlier ones; an id that is not
/// `<namespace>:<path>` is left out.
pub(super) fn register(mut kinds: Vec<String>) {
    kinds.retain(|kind| Identifier::parse(kind).is_ok());
    kinds.sort();
    kinds.dedup();
    ANY.store(!kinds.is_empty(), Ordering::Relaxed);
    *TYPES.write().unwrap_or_else(PoisonError::into_inner) = kinds;
}

fn registered(kind: &str) -> bool {
    ANY.load(Ordering::Relaxed)
        && TYPES
            .read()
            .unwrap_or_else(PoisonError::into_inner)
            .iter()
            .any(|k| k == kind)
}

/// The orthographic projection of an element `size` GUI pixels big: x right, y down, z toward
/// the viewer within `+-depth`, around the centre; reversed depth, nearer greater.
fn projection(size: [f32; 2], depth: f32) -> Mat4 {
    Mat4::from_cols(
        Vec4::new(2.0 / size[0], 0.0, 0.0, 0.0),
        Vec4::new(0.0, -2.0 / size[1], 0.0, 0.0),
        Vec4::new(0.0, 0.0, 0.5 / depth, 0.0),
        Vec4::new(0.0, 0.0, 0.5, 1.0),
    )
}

impl Game<'_> {
    /// `DrawContext::picture_in_picture` on a screen's `batch`: `rect` is x0, y0, x1, y1.
    pub(in crate::game) fn native_draw_picture_in_picture(
        &self,
        batch: &mut HudBatch,
        element: &PictureInPictureElement,
        rect: [f32; 4],
    ) -> Result<(), PictureInPictureError> {
        // A client's call: a logical server (the integrated server thread too) has no screen.
        if self.is_logical_server() {
            return Err(PictureInPictureError::Unavailable);
        }
        if !registered(&element.kind) {
            return Err(PictureInPictureError::UnknownElement);
        }
        let [x0, y0, x1, y1] = rect;
        let size = [x1 - x0, y1 - y0];
        if !rect.iter().all(|v| v.is_finite()) || size.iter().any(|&s| s <= 0.0) {
            return Err(PictureInPictureError::BadRect);
        }
        let pixels = size.map(|s| (s * batch.scale).ceil());
        if pixels
            .iter()
            .any(|&p| p > MAX_PICTURE_IN_PICTURE_SIDE as f32)
        {
            return Err(PictureInPictureError::TooLarge);
        }
        let depth = size[0].max(size[1]);
        let white = self
            .gui
            .atlas
            .sprites
            .get("horizon/white")
            .map_or([0.0; 2], |r| [(r.u0 + r.u1) / 2.0, (r.v0 + r.v1) / 2.0]);
        let mut draw = SCRATCH.with_borrow_mut(Option::take).unwrap_or_default();
        // The view only keeps lines in front of the camera: every depth of the element is.
        draw.reset(
            [0.0; 3],
            Mat4::from_translation(Vec3::new(0.0, 0.0, -(depth + 1.0))),
            white,
        );
        self.native_render_picture_in_picture(element, size, &mut draw);
        // Its text's new glyphs upload with this screen's batch.
        batch.patches.append(&mut self.text_patches.borrow_mut());
        let geometry = draw.batch();
        let pip = PipDraw {
            size: pixels.map(|p| p as u32),
            view_proj: projection(size, depth),
            quads: geometry.quads.to_vec(),
            quads_through: geometry.quads_through.to_vec(),
            lines: geometry.lines.to_vec(),
            lines_through: geometry.lines_through.to_vec(),
        };
        SCRATCH.with_borrow_mut(|kept| *kept = Some(draw));
        batch.picture_in_picture(pip, rect);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::{host::draw::GameDrawContext, native_entity_refs::tests::with_client_game};
    use horizon_client::hud::Blend;
    use horizon_client::world_geometry::WorldGeometry;
    use mod_api::__private::game::RegistrationContextNew as _;
    use mod_api::{
        ClientHost, Compound, DrawContext, Hooks, ModEntry, RegisterPictureInPictureRenderersEvent,
        RenderPictureInPictureEvent, WorldDepth, WorldLine, WorldQuad,
    };

    struct Gear;
    #[mod_api::__subscriptions]
    impl Hooks for Gear {
        fn register_picture_in_picture_renderers(
            &self,
            _: &mod_api::RegistrationContext,
            event: &mut RegisterPictureInPictureRenderersEvent<'_>,
        ) {
            event.elements.push("gear:preview".to_string());
        }
        fn render_picture_in_picture(
            &self,
            _: &dyn ClientHost,
            event: &mut RenderPictureInPictureEvent<'_>,
        ) {
            if event.element.kind != "gear:preview" {
                return;
            }
            let [w, h] = event.size;
            let corner =
                |x: f64, y: f64, z: f64| [x * f64::from(w) / 2.0, y * f64::from(h) / 2.0, z];
            event
                .draw
                .quads(&[WorldQuad::new(
                    [
                        corner(-0.5, -0.5, 0.0),
                        corner(0.5, -0.5, 0.0),
                        corner(0.5, 0.5, 0.0),
                        corner(-0.5, 0.5, 0.0),
                    ],
                    0xFF33_66CC,
                    WorldDepth::Tested,
                )])
                .unwrap();
            event
                .draw
                .lines(&[WorldLine::new(
                    corner(-1.0, 0.9, 1.0),
                    corner(1.0, 0.9, 1.0),
                    0xFFFF_FFFF,
                    1.0,
                    WorldDepth::Tested,
                )])
                .unwrap();
        }
    }

    // A registered element drawn by a screen: the mod's geometry is kept for the off-screen
    // target (sized as the rectangle in pixels), and the GUI pass holds one textured quad over
    // the rectangle, cut by the screen's clip; an unregistered type, a bad rectangle and no
    // element at all draw nothing.
    #[test]
    #[ignore = "daily"]
    fn a_picture_in_picture_element_draws_off_screen_and_composites_at_its_rectangle() {
        crate::game::in_own_process(
            "game::native_picture_in_picture::tests::a_picture_in_picture_element_draws_off_screen_and_composites_at_its_rectangle",
            || {
                with_client_game(|game| {
                    mod_platform::__private::install(
                        vec![ModEntry::new("gear", Box::new(Gear))].into(),
                    );
                    let mut elements = Vec::new();
                    Game::native_register_picture_in_picture_renderers(
                        &mod_api::RegistrationContext::new(),
                        &mut elements,
                    );
                    register(elements);
                    let element = PictureInPictureElement::new("gear:preview", Compound::new());

                    let mut batch = HudBatch::scratch([640, 480]);
                    let scale = batch.scale;
                    assert!(batch.pips.is_empty(), "nothing is made until one is drawn");
                    {
                        let mut context = GameDrawContext::new(game, &mut batch);
                        let unknown = PictureInPictureElement::new("gear:other", Compound::new());
                        assert_eq!(
                            context.picture_in_picture(&unknown, [0.0, 0.0, 10.0, 10.0]),
                            Err(PictureInPictureError::UnknownElement)
                        );
                        assert_eq!(
                            context.picture_in_picture(&element, [5.0, 5.0, 5.0, 9.0]),
                            Err(PictureInPictureError::BadRect)
                        );
                        assert_eq!(
                            context.picture_in_picture(&element, [0.0, 0.0, 1.0e6, 10.0]),
                            Err(PictureInPictureError::TooLarge)
                        );
                    }
                    assert!(batch.pips.is_empty() && batch.vertices.is_empty());

                    {
                        let mut context = GameDrawContext::new(game, &mut batch);
                        context.push_clip([0.0, 0.0, 30.0, 40.0]).unwrap();
                        context
                            .picture_in_picture(&element, [10.0, 10.0, 50.0, 40.0])
                            .unwrap();
                    }
                    // The off-screen pass: the mod's quad and line, in a target of the
                    // rectangle's size in pixels, with the projection that centres it.
                    assert_eq!(batch.pips.len(), 1);
                    let pip = &batch.pips[0];
                    assert_eq!(
                        pip.size,
                        [(40.0 * scale).ceil() as u32, (30.0 * scale).ceil() as u32]
                    );
                    assert_eq!((pip.quads.len(), pip.lines.len()), (4, 1));
                    assert!(pip.quads_through.is_empty() && pip.lines_through.is_empty());
                    let centre = pip.view_proj.project_point3(Vec3::ZERO);
                    assert!((centre.x, centre.y, centre.z) == (0.0, 0.0, 0.5));
                    // The GUI pass: one textured quad of that picture, cut by the clip.
                    let runs = batch.runs();
                    assert_eq!(runs.len(), 1);
                    assert!(matches!(runs[0].1, Blend::Picture(_)));
                    assert_eq!(runs[0].0.len(), 6);
                    let xs = || batch.vertices.iter().map(|v| v.pos[0]);
                    let ys = || batch.vertices.iter().map(|v| v.pos[1]);
                    assert_eq!(xs().fold(f32::INFINITY, f32::min), 10.0);
                    assert_eq!(
                        xs().fold(f32::NEG_INFINITY, f32::max),
                        30.0,
                        "cut at the clip"
                    );
                    assert_eq!(ys().fold(f32::NEG_INFINITY, f32::max), 40.0);

                    // The real passes on the HUD pipeline: the off-screen target is drawn, then
                    // shown over the rectangle (a 64x64 screen, the rectangle 16..48).
                    let size = [64, 64];
                    let mut batch = HudBatch::scratch(size);
                    GameDrawContext::new(game, &mut batch)
                        .picture_in_picture(&element, [16.0, 16.0, 48.0, 48.0])
                        .unwrap();
                    let pixels = match horizon_client::gfx::entity_pixel_test::render_hud(
                        &batch,
                        &game.gui.atlas,
                        size,
                    ) {
                        Ok(pixels) => pixels,
                        // The CPU side above is checked everywhere; the pixels need a GPU.
                        Err(e) if e.contains("no software Vulkan adapter") => {
                            eprintln!("{e}: pixel checks skipped");
                            return;
                        }
                        Err(e) => panic!("software Vulkan draw: {e}"),
                    };
                    let at = |x: u32, y: u32| -> [u8; 4] {
                        pixels[((y * size[0] + x) * 4) as usize..][..4]
                            .try_into()
                            .unwrap()
                    };
                    assert_eq!(batch.scale, 1.0, "the screen's pixels are GUI pixels");
                    assert_eq!(at(32, 30), [0x33, 0x66, 0xCC, 255], "the quad");
                    assert_eq!(
                        at(20, 20),
                        [0, 0, 0, 255],
                        "in the rectangle, nothing drawn"
                    );
                    assert_eq!(at(60, 60), [0, 0, 0, 255], "outside the rectangle");
                    assert!(
                        (44..48).any(|y| at(32, y) == [255, 255, 255, 255]),
                        "the line, nearer than the quad"
                    );
                });
            },
        );
    }

    struct Content;
    #[mod_api::__subscriptions]
    impl Hooks for Content {
        fn register_picture_in_picture_renderers(
            &self,
            _: &mod_api::RegistrationContext,
            event: &mut RegisterPictureInPictureRenderersEvent<'_>,
        ) {
            for kind in ["gear:item", "gear:entity", "gear:text"] {
                event.elements.push(kind.to_string());
            }
        }
        fn render_picture_in_picture(
            &self,
            _: &dyn ClientHost,
            event: &mut RenderPictureInPictureEvent<'_>,
        ) {
            use crate::game::api_values::TryIntoApi as _;
            // Sixteen pixels a block, row-major 3x4, moved to (x, y).
            let at = |x: f32, y: f32| [16.0, 0.0, 0.0, x, 0.0, 16.0, 0.0, y, 0.0, 0.0, 16.0, 0.0];
            match event.element.kind.as_str() {
                "gear:item" => {
                    let stack = horizon_client::items::ItemStack::new("minecraft:diamond_sword", 1)
                        .try_into_api()
                        .unwrap();
                    assert!(event.draw.draw_item(
                        &stack,
                        mod_api::ItemDisplayContext::Gui,
                        at(0.0, 0.0)
                    ));
                }
                "gear:entity" => {
                    let look = mod_api::GuiEntityLook::Turned {
                        yaw: 30.0,
                        pitch: 0.0,
                    };
                    let view =
                        mod_api::GuiEntityView::new([-16.0, -24.0, 16.0, 24.0], 20.0, 0.0, look);
                    event
                        .draw
                        .draw_entity(&mod_api::GuiEntity::kind("minecraft:zombie"), view)
                        .unwrap();
                }
                "gear:text" => {
                    let text = mod_api::Text::literal("Hi");
                    let width = event
                        .draw
                        .draw_text(&text, at(-8.0, -4.0), 0xFF_FFFF, None)
                        .unwrap();
                    assert!(width > 0.0);
                }
                _ => {}
            }
        }
    }

    // An element draws what vanilla's picture-in-picture elements do: an item, a living entity
    // and text reach the off-screen batch as textured quads (here with the real passes when a
    // GPU adapter exists), and a block and an atlas sprite draw through the same route.
    #[test]
    #[ignore = "daily"]
    fn an_element_draws_items_entities_blocks_text_and_sprites_off_screen() {
        crate::game::in_own_process(
            "game::native_picture_in_picture::tests::an_element_draws_items_entities_blocks_text_and_sprites_off_screen",
            || {
                with_client_game(|game| {
                    mod_platform::__private::install(
                        vec![ModEntry::new("gear", Box::new(Content))].into(),
                    );
                    let mut elements = Vec::new();
                    Game::native_register_picture_in_picture_renderers(
                        &mod_api::RegistrationContext::new(),
                        &mut elements,
                    );
                    register(elements);
                    let size = [64, 64];
                    let mut counts = Vec::new();
                    for kind in ["gear:item", "gear:entity", "gear:text"] {
                        let element = PictureInPictureElement::new(kind, Compound::new());
                        let mut batch = HudBatch::scratch(size);
                        GameDrawContext::new(game, &mut batch)
                            .picture_in_picture(&element, [0.0, 0.0, 64.0, 64.0])
                            .unwrap();
                        let pip = &batch.pips[0];
                        assert!(
                            pip.quads.len() >= 4 && pip.quads.len().is_multiple_of(4),
                            "{kind}"
                        );
                        assert!(pip.lines.is_empty() && pip.quads_through.is_empty());
                        counts.push(pip.quads.len());
                        let pixels = match horizon_client::gfx::entity_pixel_test::render_hud(
                            &batch,
                            &game.gui.atlas,
                            size,
                        ) {
                            Ok(pixels) => pixels,
                            Err(e) if e.contains("no software Vulkan adapter") => continue,
                            Err(e) => panic!("software Vulkan draw: {e}"),
                        };
                        let lit = pixels
                            .as_chunks::<4>()
                            .0
                            .iter()
                            .filter(|p| p[..3] != [0, 0, 0])
                            .count();
                        assert!(lit > 8, "{kind} reaches the screen ({lit} pixels)");
                    }
                    assert!(
                        counts[1] >= 4 * 6 * 6,
                        "a mob is several boxes ({})",
                        counts[1]
                    );
                    assert_eq!(counts[2] % 8, 0, "two glyphs or more");

                    // A block and an atlas sprite, straight on a view.
                    let mut geometry = WorldGeometry::default();
                    geometry.reset([0.0; 3], Mat4::IDENTITY, [0.0; 2]);
                    let at = [
                        16.0, 0.0, 0.0, 0.0, 0.0, 16.0, 0.0, 0.0, 0.0, 0.0, 16.0, 0.0,
                    ];
                    assert!(game.native_pip_block(&mut geometry, "minecraft:stone", &[], at));
                    assert!(!game.native_pip_block(&mut geometry, "minecraft:no_such", &[], at));
                    let blocks = geometry.batch().quads.len();
                    assert!(blocks >= 24, "a stone block has six faces ({blocks})");
                    let corners = [
                        [0.0, 0.0, 0.0],
                        [0.0, 1.0, 0.0],
                        [1.0, 1.0, 0.0],
                        [1.0, 0.0, 0.0],
                    ];
                    assert!(game.native_pip_sprite(
                        &mut geometry,
                        "block/stone",
                        corners,
                        [0.0, 0.0, 16.0, 16.0],
                        0xFF_FFFF,
                        at
                    ));
                    assert_eq!(geometry.batch().quads.len(), blocks + 4);
                    assert!(!game.native_pip_sprite(
                        &mut geometry,
                        "block/no_such",
                        corners,
                        [0.0; 4],
                        0,
                        at
                    ));
                });
            },
        );
    }
}
