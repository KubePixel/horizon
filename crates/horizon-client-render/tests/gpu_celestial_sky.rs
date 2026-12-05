//! `celestial_sky` on a real device, offscreen: the listener runs inside the frame's sky pass,
//! the triangles it submits are in the frame's picture (a gradient from its vertex colours, the
//! sky left around them), they are camera-relative, and a frame whose sky is blocked never asks
//! the listener. Run with
//! `cargo test -p horizon-client-render --test gpu_celestial_sky -- --ignored`.
#[path = "gpu_support/mod.rs"]
mod gpu;

use glam::{DVec3, Vec3};
use horizon_client_render::render_slots::celestial_sky::{
    self, CelestialDrawError, CelestialSky, CelestialVertex,
};
use std::sync::atomic::{
    AtomicUsize,
    Ordering::Relaxed,
};

const OFF: usize = 0;
const DRAW: usize = 1;
static MODE: AtomicUsize = AtomicUsize::new(DRAW);
static CALLED: AtomicUsize = AtomicUsize::new(0);

fn draw(sky: &mut CelestialSky<'_>) {
    CALLED.fetch_add(1, Relaxed);
    let rotation = sky.star_rotation();
    // At angle zero the panel sits 80 blocks south, beyond this frame's terrain far plane.
    let corners = [[-62.0, 40.0], [62.0, 40.0], [62.0, -40.0], [-62.0, -40.0]];
    let uvs = [[1.0, 0.0], [0.0, 0.0], [0.0, 1.0], [1.0, 1.0]];
    let vertices = [0, 1, 2, 0, 2, 3].map(|i| {
        let [x, y] = corners[i];
        CelestialVertex {
            position: rotation
                .transform_vector3(Vec3::new(80.0, y, -x))
                .to_array(),
            uv: uvs[i],
            color: if i < 2 { [0.1, 1.0, 0.2, 1.0] } else { [1.0, 0.1, 0.15, 1.0] },
        }
    });
    let sprite = mod_api::AtlasRegion::new([0.0, 0.0, 1.0, 1.0], [16; 2]);
    // The engine refuses a batch that is not whole triangles, or has a vertex out of range.
    assert_eq!(
        sky.draw_triangles(sprite, &vertices[..5]),
        Err(CelestialDrawError::IncompleteTriangle)
    );
    let mut invalid = vertices;
    invalid[5].color[0] = f32::NAN;
    assert_eq!(
        sky.draw_triangles(sprite, &invalid),
        Err(CelestialDrawError::InvalidVertex)
    );
    sky.draw_triangles(sprite, &vertices).unwrap();
}

#[test]
#[ignore = "requires a Vulkan/Metal/DX12 adapter"]
fn a_celestial_sky_listener_draws_camera_relative_triangles_into_the_sky_pass() {
    celestial_sky::install(|| match MODE.load(Relaxed) {
        OFF => None,
        _ => Some(draw),
    });
    gpu::with_renderer(|renderer| {
        renderer.set_world_post(1.0, false, false, 1.0, 0.0);
        let hud = gpu::hud();
        let mut frame = gpu::frame(&hud, DVec3::new(8.0, 104.0, 0.5));
        frame.depth_far = 64.0;
        frame.skybox = true;
        frame.sky.sky_color = [0.1, 0.2, 0.3];
        frame.sky.fog_color = frame.sky.sky_color;
        let width = gpu::SIZE[0];
        let changed = |from: &[[u8; 4]], to: &[[u8; 4]]| {
            from.iter().zip(to).filter(|(a, b)| a != b).count()
        };
        let mut shot = |mode, frame: &horizon_client_render::gfx::Frame<'_>| {
            MODE.store(mode, Relaxed);
            gpu::snapshot(renderer, frame)
        };

        let stock = shot(OFF, &frame);
        assert_eq!(CALLED.load(Relaxed), 0, "no listener, no ask");
        let nebula = shot(DRAW, &frame);
        assert_eq!(CALLED.load(Relaxed), 1, "asked once in the frame's sky pass");
        let top = gpu::at(&nebula, width, 110, 53);
        let bottom = gpu::at(&nebula, width, 110, 127);
        assert!(top[1] > 200 && top[0] < 90, "green end of the gradient: {top:?}");
        assert!(bottom[0] > 200 && bottom[1] < 90, "red end of the gradient: {bottom:?}");
        let difference = changed(&stock, &nebula);
        assert!(difference > 7_000, "the picture changed only {difference} pixels");

        // The layer is camera-relative: a far-away camera draws the same picture.
        frame.camera = DVec3::new(2_090_111.25, 203.0, -4_983_841.0);
        frame.eye = frame.camera;
        let translated = shot(DRAW, &frame);
        assert_eq!(changed(&nebula, &translated), 0, "the camera's position does not move the sky");
        frame.camera = DVec3::new(8.0, 104.0, 0.5);
        frame.eye = frame.camera;

        // With the sky blocked the engine draws none and never asks the listener.
        let asked = CALLED.load(Relaxed);
        frame.sky_blocked = true;
        let blocked_stock = shot(OFF, &frame);
        let blocked = shot(DRAW, &frame);
        assert_eq!(CALLED.load(Relaxed), asked, "a blocked sky does not ask");
        assert_eq!(changed(&blocked_stock, &blocked), 0, "and the picture has no mod triangles");
    });
}
