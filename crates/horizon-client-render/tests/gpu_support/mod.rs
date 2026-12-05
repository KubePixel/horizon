//! Shared by the GPU hook tests: a hidden window, an offscreen `Renderer` on the machine's
//! adapter, one frame to draw, a frame's pixels read back, and a mod pass that paints a
//! rectangle of a target. Each test file is its own process, so its `render_slots::install` is its own.
// Each test file uses its own share of these helpers.
#![allow(dead_code)]

use client::{
    gfx::{Frame, Renderer, ScreenshotRequest},
    graphics::GraphicsApi,
    hud::{GuiScale, HudBatch},
    mesher::{SectionMesh, TerrainVertex},
};
use horizon_client_render as client;
use std::{
    panic::{self, AssertUnwindSafe},
    path::Path,
    sync::Arc,
};
use winit::{
    application::ApplicationHandler,
    event::WindowEvent,
    event_loop::{ActiveEventLoop, EventLoop},
    window::{Window, WindowId},
};

pub const SIZE: [u32; 2] = [320, 180];
const GUI: GuiScale = GuiScale {
    requested: 0,
    unicode: false,
};

/// Runs `body` on a renderer that draws offscreen (a hidden window, as the fixtures do), in the
/// event loop's own thread. A panic in `body` is raised again here.
pub fn with_renderer<F: FnOnce(&mut Renderer)>(body: F) {
    let mut builder = EventLoop::builder();
    #[cfg(target_os = "linux")]
    {
        use winit::platform::x11::EventLoopBuilderExtX11;
        builder.with_x11().with_any_thread(true);
    }
    #[cfg(target_os = "windows")]
    {
        use winit::platform::windows::EventLoopBuilderExtWindows;
        builder.with_any_thread(true);
    }
    let event_loop = builder
        .build()
        .expect("an event loop for the hidden window");
    let mut app = App {
        body: Some(body),
        outcome: None,
    };
    event_loop.run_app(&mut app).unwrap();
    if let Some(Err(panic)) = app.outcome {
        panic::resume_unwind(panic);
    }
}

struct App<F> {
    body: Option<F>,
    outcome: Option<Result<(), Box<dyn std::any::Any + Send>>>,
}

impl<F: FnOnce(&mut Renderer)> ApplicationHandler for App<F> {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        let Some(body) = self.body.take() else {
            return;
        };
        let window = Arc::new(
            event_loop
                .create_window(Window::default_attributes().with_visible(false))
                .unwrap(),
        );
        let zero = [0; 4];
        let white = [255; 16 * 16 * 4];
        let mut renderer = pollster::block_on(Renderer::new(
            window,
            true,
            &white,
            16,
            16,
            1,
            &[],
            &[],
            (&white, 16, 16),
            (&zero, 1, 1),
            (&zero, 1, 1),
            (&zero, 1),
            Arc::new(client::gfx::panorama::Faces::colour([0, 0, 0, 255])),
            None,
            None,
            GraphicsApi::Vulkan,
            false,
            (true, false),
            &client::graphics::Graphics::default(),
            Default::default(),
            Default::default(),
        ))
        .unwrap();
        renderer.resize(SIZE[0], SIZE[1]);
        renderer.fullbright = true;
        self.outcome = Some(panic::catch_unwind(AssertUnwindSafe(|| {
            body(&mut renderer)
        })));
        event_loop.exit();
    }

    fn window_event(&mut self, _: &ActiveEventLoop, _: WindowId, _: WindowEvent) {}
}

/// The fixtures' frame: the camera at `camera`, no HUD, no entities, no hand.
pub fn frame(hud: &HudBatch, camera: glam::DVec3) -> Frame<'_> {
    Frame {
        weather: &[],
        weather_time: client::weather::Time::new(0, 0.0),
        camera,
        yaw: 0.0,
        pitch: 0.0,
        fov_degrees: 85.0,
        eye: camera,
        eye_rotation: [0.0, 0.0],
        first_person: true,
        bob: glam::Mat4::IDENTITY,
        spin: glam::Mat4::IDENTITY,
        sky: client::environment::Sky::default(),
        shadow_scene_revision: (0, 0),
        shadow_cache: false,
        distance: 128.0,
        detail_distance: 128.0,
        depth_far: 1000.0,
        underwater: false,
        water_plane: None,
        cave_culling: false,
        title: false,
        gui_only: false,
        sky_blocked: false,
        skybox: false,
        end_sky: false,
        end_sky_sprite: None,
        boss_world_fog: false,
        environment_fog: None,
        water_fog: [0.0; 3],
        fog: None,
        dark_disc: false,
        outline: Vec::new(),
        outline_after_terrain: false,
        outline_high_contrast: false,
        pvp: Default::default(),
        debug_lines: &[],
        debug_lines_on_top: &[],
        debug_crosshair: &[],
        hud,
        glint_alpha: 0.75,
        glint_ticks: 0.0,
        nether_lighting: false,
        entities: &[],
        static_block_entities: &[],
        visible_static_block_entity_sections: &[],
        static_block_entity_stats: Default::default(),
        entity_motion: &[],
        entity_motion_posed: &[],
        entity_spans: &[],
        skin: None,
        glowing: &[],
        dynamic_lights: &[],
        colored_lights: &[],
        emissive_layers: &[],
        clouds: None,
        lightning: Default::default(),
        additive: &[],
        see_through: &[],
        world_primitives: Default::default(),
        shadow_only: &[],
        celestial: &[],
        stars: None,
        hand: &[],
        hand_items: &[],
        hand_fov_degrees: 70.0,
        screen: &[],
        pack: Default::default(),
        border: None,
        game_time: 0.0,
        shader_game_time: 0.0,
        end_portal_sprites: [[0.0; 4]; 2],
        crumbling_sprite: [0.0; 4],
        ticks: 0,
        darkness: (0.0, 0.0),
        night_vision: 0.0,
        block_flicker: 0.0,
        boss_darken: 0.0,
        chunk_fade: 0.0,
        post_effects: client::post_chain::Request::none(),
        menu_blur: None,
    }
}

/// The HUD the frames are drawn with: empty at the window's own scale.
pub fn hud() -> HudBatch {
    HudBatch::new(SIZE, GUI)
}

/// Draws `frame` once and reads the window picture back, RGBA, `SIZE` pixels by row.
pub fn snapshot(renderer: &mut Renderer, frame: &Frame<'_>) -> Vec<[u8; 4]> {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("frame.png");
    renderer.screenshot = Some(ScreenshotRequest {
        path: path.clone(),
        size: None,
        scaled: false,
        background: false,
    });
    renderer.render(frame).unwrap();
    renderer.wait_submissions();
    renderer
        .screenshot_result
        .take()
        .expect("frame readback")
        .unwrap()
        .save()
        .unwrap();
    read_png(&path)
}

/// The RGBA pixels of a PNG the renderer wrote, by row.
pub fn read_png(path: &Path) -> Vec<[u8; 4]> {
    let decoder = png::Decoder::new(std::io::BufReader::new(std::fs::File::open(path).unwrap()));
    let mut reader = decoder.read_info().unwrap();
    let mut bytes = vec![0; reader.output_buffer_size().unwrap()];
    let info = reader.next_frame(&mut bytes).unwrap();
    assert_eq!(info.color_type, png::ColorType::Rgba);
    bytes.truncate(info.buffer_size());
    bytes.as_chunks::<4>().0.to_vec()
}

/// The pixel at (`x`, `y`) of a picture `width` pixels wide.
pub fn at(pixels: &[[u8; 4]], width: u32, x: u32, y: u32) -> [u8; 4] {
    pixels[(y * width + x) as usize]
}

/// Paints `color` into the `[x, y, width, height]` rectangle of `target` (in `format`), keeping
/// what is there everywhere else: a mod's draw, submitted in the frame's encoder.
pub fn paint(
    device: &wgpu::Device,
    encoder: &mut wgpu::CommandEncoder,
    target: &wgpu::TextureView,
    format: wgpu::TextureFormat,
    rect: [u32; 4],
    color: [f32; 4],
) {
    let source = format!(
        r#"
@vertex fn vs(@builtin(vertex_index) i: u32) -> @builtin(position) vec4<f32> {{
    let corners = array<vec2<f32>, 3>(vec2(-1.0, -1.0), vec2(3.0, -1.0), vec2(-1.0, 3.0));
    return vec4<f32>(corners[i], 0.0, 1.0);
}}
@fragment fn fs() -> @location(0) vec4<f32> {{
    return vec4<f32>({:?}, {:?}, {:?}, {:?});
}}
"#,
        color[0], color[1], color[2], color[3]
    );
    let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: Some("gpu test paint"),
        source: wgpu::ShaderSource::Wgsl(source.into()),
    });
    let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some("gpu test paint"),
        layout: None,
        vertex: wgpu::VertexState {
            module: &module,
            entry_point: Some("vs"),
            compilation_options: Default::default(),
            buffers: &[],
        },
        primitive: Default::default(),
        depth_stencil: None,
        multisample: Default::default(),
        fragment: Some(wgpu::FragmentState {
            module: &module,
            entry_point: Some("fs"),
            compilation_options: Default::default(),
            targets: &[Some(wgpu::ColorTargetState {
                format,
                blend: None,
                write_mask: wgpu::ColorWrites::ALL,
            })],
        }),
        multiview_mask: None,
        cache: None,
    });
    let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
        label: Some("gpu test paint"),
        color_attachments: &[Some(wgpu::RenderPassColorAttachment {
            view: target,
            resolve_target: None,
            depth_slice: None,
            ops: wgpu::Operations {
                load: wgpu::LoadOp::Load,
                store: wgpu::StoreOp::Store,
            },
        })],
        depth_stencil_attachment: None,
        timestamp_writes: None,
        occlusion_query_set: None,
        multiview_mask: None,
    });
    pass.set_pipeline(&pipeline);
    pass.set_scissor_rect(rect[0], rect[1], rect[2], rect[3]);
    pass.draw(0..3, 0..1);
}

/// Copies `texture`'s picture into a buffer in `encoder`'s order; read it with [`read_buffer`]
/// once the frame has been submitted.
pub fn copy_out(
    device: &wgpu::Device,
    encoder: &mut wgpu::CommandEncoder,
    texture: &wgpu::Texture,
) -> wgpu::Buffer {
    let row = (texture.width() * 4).next_multiple_of(wgpu::COPY_BYTES_PER_ROW_ALIGNMENT);
    let buffer = device.create_buffer(&wgpu::BufferDescriptor {
        label: None,
        size: u64::from(row * texture.height()),
        usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });
    encoder.copy_texture_to_buffer(
        texture.as_image_copy(),
        wgpu::TexelCopyBufferInfo {
            buffer: &buffer,
            layout: wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(row),
                rows_per_image: None,
            },
        },
        texture.size(),
    );
    buffer
}

/// The RGBA pixels of a [`copy_out`] buffer of a `width` by `height` 8-bit BGRA or RGBA picture.
pub fn read_buffer(
    device: &wgpu::Device,
    buffer: &wgpu::Buffer,
    [width, height]: [u32; 2],
    format: wgpu::TextureFormat,
) -> Vec<[u8; 4]> {
    let slice = buffer.slice(..);
    slice.map_async(wgpu::MapMode::Read, |r| r.unwrap());
    device.poll(wgpu::PollType::wait_indefinitely()).unwrap();
    let bytes = slice.get_mapped_range().unwrap();
    let row = bytes.len() / height as usize;
    let bgra = matches!(
        format,
        wgpu::TextureFormat::Bgra8Unorm | wgpu::TextureFormat::Bgra8UnormSrgb
    );
    assert_eq!(
        format.block_copy_size(None),
        Some(4),
        "an 8-bit picture: {format:?}"
    );
    let pixels = (0..height as usize)
        .flat_map(|y| {
            bytes[y * row..y * row + width as usize * 4]
                .as_chunks::<4>()
                .0
        })
        .map(|p| {
            if bgra {
                [p[2], p[1], p[0], p[3]]
            } else {
                [p[0], p[1], p[2], p[3]]
            }
        })
        .collect();
    drop(bytes);
    buffer.unmap();
    pixels
}

/// A section's wall across x 0..16, y 0..16 at z = 12, in `color`, facing the camera both ways.
pub fn wall(color: u32) -> SectionMesh {
    let mut mesh = SectionMesh::default();
    let corners = [
        [0., 0., 12.],
        [0., 16., 12.],
        [16., 16., 12.],
        [16., 0., 12.],
    ];
    let uvs = [[0., 1.], [0., 0.], [1., 0.], [1., 1.]];
    for order in [[0, 1, 2, 3], [3, 2, 1, 0]] {
        for i in order {
            mesh.solid
                .push(TerrainVertex::new(corners[i], uvs[i], 0, color, 0xf0f0));
        }
    }
    mesh.sort_solid();
    mesh
}
