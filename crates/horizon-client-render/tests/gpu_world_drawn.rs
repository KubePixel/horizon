//! `world_drawn` on a real device, offscreen: the listener runs once per frame with the frame's
//! target, camera and size, and a draw it submits in the frame's encoder is in the picture the
//! frame returns. Run with `cargo test -p horizon-client-render --test gpu_world_drawn -- --ignored`.
#[path = "gpu_support/mod.rs"]
mod gpu;

use glam::DVec3;
use horizon_client_render::render_slots::{self, Slots, WorldDrawn};
use std::sync::{
    Mutex,
    atomic::{AtomicBool, Ordering},
};

/// Whether the listener paints `RECT` (the mod's draw) on each frame.
static PAINT: AtomicBool = AtomicBool::new(false);
static CALLS: Mutex<Vec<Call>> = Mutex::new(Vec::new());
const RECT: [u32; 4] = [40, 30, 100, 60];
const PAINTED: [f32; 4] = [1.0, 0.0, 1.0, 1.0];

#[derive(Debug, PartialEq)]
struct Call {
    size: [u32; 2],
    camera: DVec3,
}

fn listener(world: &mut WorldDrawn<'_>) {
    CALLS.lock().unwrap().push(Call {
        size: world.size,
        camera: world.camera,
    });
    if PAINT.load(Ordering::Relaxed) {
        gpu::paint(
            world.device,
            world.encoder,
            world.color_view,
            world.color_format,
            RECT,
            PAINTED,
        );
    }
}

#[test]
#[ignore = "requires a Vulkan/Metal/DX12 adapter"]
fn a_world_drawn_listener_gets_the_frame_and_its_draw_is_in_the_picture() {
    render_slots::install(Slots {
        world_views: |_| {},
        world_views_hooked: || false,
        world_view_drawn: |_| {},
        world_drawn: listener,
        hand_drawn: |_| {},
        render_needs: |_| {},
        world_drawn_hooked: || true,
        hand_drawn_hooked: || false,
    });
    let camera = DVec3::new(8.0, 104.0, 0.5);
    gpu::with_renderer(|renderer| {
        let hud = gpu::hud();
        let frame = gpu::frame(&hud, camera);
        let plain = gpu::snapshot(renderer, &frame);
        let calls = std::mem::take(&mut *CALLS.lock().unwrap());
        assert_eq!(
            calls,
            [Call {
                size: gpu::SIZE,
                camera
            }],
            "the listener runs once, with the frame's size and camera"
        );

        PAINT.store(true, Ordering::Relaxed);
        let painted = gpu::snapshot(renderer, &frame);
        PAINT.store(false, Ordering::Relaxed);
        let calls = std::mem::take(&mut *CALLS.lock().unwrap());
        assert_eq!(calls.len(), 1, "and once more in the painted frame");

        let [width, _] = gpu::SIZE;
        let [x0, y0, w, h] = RECT;
        let (mut inside, mut outside_changed) = (0, 0);
        for y in 0..gpu::SIZE[1] {
            for x in 0..width {
                let (a, b) = (gpu::at(&painted, width, x, y), gpu::at(&plain, width, x, y));
                let within = (x0..x0 + w).contains(&x) && (y0..y0 + h).contains(&y);
                if within {
                    inside += 1;
                    assert_eq!(a, [255, 0, 255, 255], "the mod's draw at ({x}, {y})");
                } else if a != b {
                    outside_changed += 1;
                }
            }
        }
        assert_eq!(inside, (w * h) as usize);
        assert_eq!(outside_changed, 0, "nothing else of the frame changed");
    });
}
