//! `render_needs` on a real device, offscreen: a mod that asks for the world's depth
//! (`RenderNeeds::world_depth`) gets it in `world_drawn`, sampleable, and can draw from it; one
//! that does not ask gets no wall in it. The mod's answer is read through `render_slots::needs()`
//! once a frame, so a change of answer changes the next frame. Run with
//! `cargo test -p horizon-client-render --test gpu_render_needs -- --ignored`.
#[path = "gpu_support/mod.rs"]
mod gpu;

use glam::DVec3;
use horizon_client_render::render_slots::{self, RenderNeeds, Slots, WorldDrawn};
use std::sync::{
    Mutex,
    atomic::{AtomicBool, Ordering},
};

/// Whether the mod asks for the world's depth on each frame.
static ASK_DEPTH: AtomicBool = AtomicBool::new(false);
/// The depth size `world_drawn` was given, and the frame's size, for each frame.
static DEPTH_SIZES: Mutex<Vec<([u32; 2], [u32; 2])>> = Mutex::new(Vec::new());

fn needs(needs: &mut RenderNeeds) {
    needs.world_depth = ASK_DEPTH.load(Ordering::Relaxed);
}

/// Paints the whole target green where the world's depth is a surface (reversed depth: 0 is the
/// sky) and magenta where it is none: what a mod draws from the depth it was handed.
fn world(world: &mut WorldDrawn<'_>) {
    DEPTH_SIZES
        .lock()
        .unwrap()
        .push((world.depth_size, world.size));
    paint_from_depth(world);
}

fn paint_from_depth(world: &mut WorldDrawn<'_>) {
    let source = r#"
@group(0) @binding(0) var depth: texture_depth_2d;
@vertex fn vs(@builtin(vertex_index) i: u32) -> @builtin(position) vec4<f32> {
    let corners = array<vec2<f32>, 3>(vec2(-1.0, -1.0), vec2(3.0, -1.0), vec2(-1.0, 3.0));
    return vec4<f32>(corners[i], 0.0, 1.0);
}
@fragment fn fs(@builtin(position) p: vec4<f32>) -> @location(0) vec4<f32> {
    let d = textureLoad(depth, vec2<i32>(i32(p.x), i32(p.y)), 0);
    if d > 0.0 {
        return vec4<f32>(0.0, 1.0, 0.0, 1.0);
    }
    return vec4<f32>(1.0, 0.0, 1.0, 1.0);
}
"#;
    let device = world.device;
    let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: Some("gpu test depth"),
        source: wgpu::ShaderSource::Wgsl(source.into()),
    });
    let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: Some("gpu test depth"),
        entries: &[wgpu::BindGroupLayoutEntry {
            binding: 0,
            visibility: wgpu::ShaderStages::FRAGMENT,
            ty: wgpu::BindingType::Texture {
                sample_type: wgpu::TextureSampleType::Depth,
                view_dimension: wgpu::TextureViewDimension::D2,
                multisampled: false,
            },
            count: None,
        }],
    });
    let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
        label: Some("gpu test depth"),
        bind_group_layouts: &[Some(&layout)],
        ..Default::default()
    });
    let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("gpu test depth"),
        layout: &layout,
        entries: &[wgpu::BindGroupEntry {
            binding: 0,
            resource: wgpu::BindingResource::TextureView(world.depth),
        }],
    });
    let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some("gpu test depth"),
        layout: Some(&pipeline_layout),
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
                format: world.color_format,
                blend: None,
                write_mask: wgpu::ColorWrites::ALL,
            })],
        }),
        multiview_mask: None,
        cache: None,
    });
    let mut pass = world
        .encoder
        .begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("gpu test depth"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: world.color_view,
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
    pass.set_bind_group(0, &bind_group, &[]);
    pass.draw(0..3, 0..1);
}

#[test]
#[ignore = "requires a Vulkan/Metal/DX12 adapter"]
fn a_render_needs_answer_of_world_depth_is_the_depth_the_frame_draws() {
    render_slots::install(Slots {
        world_views: |_| {},
        world_views_hooked: || false,
        world_view_drawn: |_| {},
        world_drawn: world,
        hand_drawn: |_| {},
        render_needs: needs,
        world_drawn_hooked: || true,
        hand_drawn_hooked: || false,
    });
    let camera = DVec3::new(8.0, 104.0, 0.5);
    gpu::with_renderer(|renderer| {
        // A white wall 11.5 blocks ahead of the camera, as the world views fixture draws it.
        renderer.upload((0, 10, 0), &gpu::wall(u32::MAX));
        let hud = gpu::hud();
        let frame = gpu::frame(&hud, camera);

        // Asked for: the depth is kept, so the wall's pixels sample as surfaces.
        assert!(!render_slots::needs().world_depth);
        ASK_DEPTH.store(true, Ordering::Relaxed);
        assert!(render_slots::needs().world_depth);
        let asked = gpu::snapshot(renderer, &frame);
        let sizes = std::mem::take(&mut *DEPTH_SIZES.lock().unwrap());
        assert_eq!(
            sizes,
            [(gpu::SIZE, gpu::SIZE)],
            "the depth is the frame's size"
        );

        let green = asked.iter().filter(|p| **p == [0, 255, 0, 255]).count();
        assert!(
            green > 1000,
            "the wall's depth samples as surfaces: {green} green pixels"
        );
        assert!(
            asked
                .iter()
                .all(|p| *p == [0, 255, 0, 255] || *p == [255, 0, 255, 255]),
            "every pixel is green (a surface) or magenta (none)"
        );

        // Not asked for: the next frame gets no depth from the mod's answer, so no wall pixel samples as a surface.
        ASK_DEPTH.store(false, Ordering::Relaxed);
        assert!(!render_slots::needs().world_depth);
        let unasked = gpu::snapshot(renderer, &frame);
        let _ = std::mem::take(&mut *DEPTH_SIZES.lock().unwrap());
        let green = unasked.iter().filter(|p| **p == [0, 255, 0, 255]).count();
        assert_eq!(green, 0, "without the need, no surface is sampled from the depth");
    });
}
