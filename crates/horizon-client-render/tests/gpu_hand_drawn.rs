//! `hand_drawn` on a real device, offscreen: it runs once per frame after `world_drawn` (even with
//! no hand drawn), with the frame's target and size, and a draw it submits in the frame's encoder
//! is in the picture the frame returns. Run with
//! `cargo test -p horizon-client-render --test gpu_hand_drawn -- --ignored`.
#[path = "gpu_support/mod.rs"]
mod gpu;

use glam::DVec3;
use horizon_client_render::render_slots::{self, HandDrawn, Slots, WorldDrawn};
use std::sync::{
    Mutex,
    atomic::{AtomicBool, Ordering},
};

/// Whether the hand listener paints `RECT` (the mod's draw) on each frame.
static PAINT: AtomicBool = AtomicBool::new(false);
/// Each hook's calls in order: `"world"` or `"hand"`.
static ORDER: Mutex<Vec<&'static str>> = Mutex::new(Vec::new());
/// The hand listener's calls: the hand's quads it was given (0 with no hand), size and camera.
static HANDS: Mutex<Vec<(usize, [u32; 2], DVec3)>> = Mutex::new(Vec::new());
const RECT: [u32; 4] = [40, 30, 100, 60];
const PAINTED: [f32; 4] = [1.0, 0.0, 1.0, 1.0];

fn world(_: &mut WorldDrawn<'_>) {
    ORDER.lock().unwrap().push("world");
}

fn hand(hand: &mut HandDrawn<'_>) {
    ORDER.lock().unwrap().push("hand");
    HANDS
        .lock()
        .unwrap()
        .push((hand.hand.len(), hand.size, hand.camera));
    if PAINT.load(Ordering::Relaxed) {
        gpu::paint(
            hand.device,
            hand.encoder,
            hand.color_view,
            hand.color_format,
            RECT,
            PAINTED,
        );
    }
}

#[test]
#[ignore = "requires a Vulkan/Metal/DX12 adapter"]
fn a_hand_drawn_listener_runs_after_the_world_and_its_draw_is_in_the_picture() {
    render_slots::install(Slots {
        world_views: |_| {},
        world_views_hooked: || false,
        world_view_drawn: |_| {},
        world_drawn: world,
        hand_drawn: hand,
        render_needs: |_| {},
        world_drawn_hooked: || true,
        hand_drawn_hooked: || true,
    });
    let camera = DVec3::new(8.0, 104.0, 0.5);
    gpu::with_renderer(|renderer| {
        let hud = gpu::hud();
        let frame = gpu::frame(&hud, camera);
        let plain = gpu::snapshot(renderer, &frame);
        assert_eq!(
            std::mem::take(&mut *ORDER.lock().unwrap()),
            ["world", "hand"],
            "the hand is drawn after the world, in the same frame"
        );
        assert_eq!(
            std::mem::take(&mut *HANDS.lock().unwrap()),
            [(0, gpu::SIZE, camera)],
            "with no hand drawn, the listener still runs, with the frame's size and camera"
        );

        PAINT.store(true, Ordering::Relaxed);
        let painted = gpu::snapshot(renderer, &frame);
        PAINT.store(false, Ordering::Relaxed);
        assert_eq!(std::mem::take(&mut *ORDER.lock().unwrap()).len(), 2);
        assert_eq!(std::mem::take(&mut *HANDS.lock().unwrap()).len(), 1);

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
