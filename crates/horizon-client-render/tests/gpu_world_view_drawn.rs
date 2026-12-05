//! `world_view_drawn` on a real device, offscreen: a view a mod asks for is drawn once a frame
//! with its id, size and target; a draw the listener submits in the view's encoder is in the
//! view's picture, and the frame's own picture is the same with the view drawn as without it.
//! Run with `cargo test -p horizon-client-render --test gpu_world_view_drawn -- --ignored`.
#[path = "gpu_support/mod.rs"]
mod gpu;

use glam::DVec3;
use horizon_client_render::render_slots::{self, Slots, WorldView, WorldViewDrawn, WorldViews};
use std::sync::{
    Mutex,
    atomic::{AtomicBool, Ordering},
};

/// Whether the mod asks for the view on each frame.
static ASK: AtomicBool = AtomicBool::new(false);
const VIEW: u64 = 7;
const VIEW_SIZE: [u32; 2] = [64, 64];
/// The left half of the view's picture: the listener paints it blue.
const RECT: [u32; 4] = [0, 0, 32, 64];
const PAINTED: [f32; 4] = [0.0, 0.0, 1.0, 1.0];
/// Each view drawn: its id, parent, nesting depth, size and camera.
static DRAWN: Mutex<Vec<(u64, Option<u64>, u32, [u32; 2], DVec3)>> = Mutex::new(Vec::new());
/// Each drawn view's picture, copied out in its encoder, and the device to read it back with.
static PICTURES: Mutex<Vec<(wgpu::Buffer, wgpu::TextureFormat)>> = Mutex::new(Vec::new());
static DEVICE: Mutex<Option<wgpu::Device>> = Mutex::new(None);

fn ask(views: &mut WorldViews) {
    if ASK.load(Ordering::Relaxed) {
        views
            .push(WorldView::new(
                VIEW,
                DVec3::new(8.0, 104.0, 0.5),
                0.0,
                0.0,
                70.0,
                VIEW_SIZE,
            ))
            .unwrap();
    }
}

fn drawn(view: &mut WorldViewDrawn<'_>) {
    DRAWN.lock().unwrap().push((
        view.id,
        view.parent,
        view.nesting_depth,
        view.size,
        view.camera,
    ));
    gpu::paint(
        view.device,
        view.encoder,
        view.color_view,
        view.color_format,
        RECT,
        PAINTED,
    );
    let buffer = gpu::copy_out(view.device, view.encoder, view.color);
    *DEVICE.lock().unwrap() = Some(view.device.clone());
    PICTURES.lock().unwrap().push((buffer, view.color_format));
}

#[test]
#[ignore = "requires a Vulkan/Metal/DX12 adapter"]
fn a_world_view_drawn_listener_gets_its_view_and_its_draw_is_in_the_view() {
    render_slots::install(Slots {
        world_views: ask,
        world_views_hooked: || true,
        world_view_drawn: drawn,
        world_drawn: |_| {},
        hand_drawn: |_| {},
        render_needs: |_| {},
        world_drawn_hooked: || false,
        hand_drawn_hooked: || false,
    });
    let camera = DVec3::new(8.0, 104.0, 0.5);
    gpu::with_renderer(|renderer| {
        let hud = gpu::hud();
        let frame = gpu::frame(&hud, camera);
        let without = gpu::snapshot(renderer, &frame);
        assert!(
            std::mem::take(&mut *DRAWN.lock().unwrap()).is_empty(),
            "no view asked for, none drawn"
        );

        ASK.store(true, Ordering::Relaxed);
        let with = gpu::snapshot(renderer, &frame);
        ASK.store(false, Ordering::Relaxed);
        let calls = std::mem::take(&mut *DRAWN.lock().unwrap());
        assert_eq!(
            calls,
            // nesting_depth is 1 for a view with no parent (render_views.rs `nesting_depth`).
            [(VIEW, None, 1, VIEW_SIZE, DVec3::new(8.0, 104.0, 0.5))],
            "the view is drawn once, with its id, size and camera"
        );
        assert!(
            with == without,
            "the frame's picture is the same with the view drawn"
        );

        let (buffer, format) = PICTURES.lock().unwrap().pop().expect("the view's picture");
        let device = DEVICE.lock().unwrap().clone().expect("the view's device");
        let picture = gpu::read_buffer(&device, &buffer, VIEW_SIZE, format);
        let [width, height] = VIEW_SIZE;
        let [x0, y0, w, h] = RECT;
        let (mut inside, mut blue_outside) = (0, 0);
        for y in 0..height {
            for x in 0..width {
                let p = gpu::at(&picture, width, x, y);
                if (x0..x0 + w).contains(&x) && (y0..y0 + h).contains(&y) {
                    inside += 1;
                    assert_eq!(p, [0, 0, 255, 255], "the mod's draw at ({x}, {y})");
                } else if p == [0, 0, 255, 255] {
                    blue_outside += 1;
                }
            }
        }
        assert_eq!(inside, (w * h) as usize);
        assert_eq!(blue_outside, 0, "the draw stays in its rectangle");
    });
}
