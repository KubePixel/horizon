//! GUI picture-in-picture elements (`DrawContext::picture_in_picture`): a mod's geometry drawn
//! off-screen into a pooled texture of the element's size, with a depth of its own, which the
//! HUD then draws as a picture at the element's rectangle (`Blend::Picture`, so the screen's
//! clips cut it like any picture). Nothing is created until a frame asks for an element.
use super::*;
use crate::gfx::world_primitives::{Batch, STAGES, WorldPrimitives};
use crate::mesher::Vertex;
use glam::Mat4;

/// The picture ids of a frame's elements: this base plus the element's index.
const ID_BASE: u64 = 1 << 62;
/// The most elements one frame draws; later ones are refused.
pub const MAX_PER_FRAME: usize = 8;
/// Frames the textures stay pooled with no element drawn.
const IDLE_FRAMES: u32 = 120;

/// One element's geometry for a frame, as the game's world draw context took it (camera-relative
/// to the origin), and the projection it is drawn with.
pub struct PipDraw {
    /// The texture's size in pixels.
    pub size: [u32; 2],
    pub view_proj: Mat4,
    pub quads: Vec<Vertex>,
    pub quads_through: Vec<Vertex>,
    pub lines: Vec<[f32; 8]>,
    pub lines_through: Vec<[f32; 8]>,
}

impl HudBatch {
    /// Draw the element `draw` as a picture over `rect` (x0, y0, x1, y1, GUI pixels): its quad is
    /// here, in order with the rest of the screen, and its texture is drawn when the batch is.
    /// False, drawing nothing, when the frame already has [`MAX_PER_FRAME`] elements.
    pub fn picture_in_picture(&mut self, draw: PipDraw, [x0, y0, x1, y1]: [f32; 4]) -> bool {
        if self.pips.len() >= MAX_PER_FRAME {
            return false;
        }
        let id = ID_BASE + self.pips.len() as u64;
        let start = self.vertices.len();
        let whole = Rect {
            u0: 0.0,
            v0: 0.0,
            u1: 1.0,
            v1: 1.0,
            w: draw.size[0],
            h: draw.size[1],
        };
        self.rect_uv(x0, y0, x1 - x0, y1 - y0, whole, u32::MAX);
        self.blend_since(start, Blend::Picture(id));
        self.pips.push(draw);
        true
    }
}

/// The pooled targets: slot `i` serves the frame's element `i`.
#[derive(Default)]
pub(super) struct Pips {
    slots: Vec<Option<Slot>>,
    idle: u32,
}

struct Slot {
    size: [u32; 2],
    texture: wgpu::Texture,
    depth: wgpu::TextureView,
    group: wgpu::BindGroup,
    primitives: WorldPrimitives,
}

fn texture(
    device: &wgpu::Device,
    size: [u32; 2],
    format: wgpu::TextureFormat,
    usage: wgpu::TextureUsages,
) -> wgpu::Texture {
    device.create_texture(&wgpu::TextureDescriptor {
        label: Some("GUI picture-in-picture"),
        size: wgpu::Extent3d {
            width: size[0],
            height: size[1],
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format,
        usage,
        view_formats: &[],
    })
}

impl HudRenderer {
    /// Draw the batch's elements into their textures, before the HUD pass that shows them.
    pub(super) fn prepare_pips(
        &mut self,
        device: &wgpu::Device,
        uploads: &mut crate::gfx::upload::Uploads,
        encoder: &mut wgpu::CommandEncoder,
        batch: &HudBatch,
    ) {
        if batch.pips.is_empty() {
            self.pips.idle += 1;
            if self.pips.idle > IDLE_FRAMES {
                self.pips.slots.clear();
            }
            return;
        }
        self.pips.idle = 0;
        let limit = device.limits().max_texture_dimension_2d;
        self.pips.slots.resize_with(batch.pips.len(), || None);
        for (index, draw) in batch.pips.iter().enumerate() {
            if draw.size.iter().any(|&side| side == 0 || side > limit) {
                self.pips.slots[index] = None;
                continue;
            }
            let reuse = self.pips.slots[index]
                .take_if(|slot| slot.size == draw.size)
                .or_else(|| {
                    // A new size keeps the old slot's pipelines, which are the costly part.
                    let kept = self.pips.slots[index].take().map(|s| s.primitives);
                    Some(self.new_pip_slot(device, draw.size, kept))
                });
            let Some(mut slot) = reuse else { continue };
            let view = batch_of(draw);
            let drawn = {
                let mut upload =
                    |buffer: &wgpu::Buffer, bytes: &[u8]| uploads.buffer(encoder, buffer, 0, bytes);
                slot.primitives.prepare(
                    device,
                    &mut upload,
                    &view,
                    draw.view_proj,
                    draw.size,
                    &self.atlas_view,
                )
            };
            let color = slot.texture.create_view(&Default::default());
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("GUI picture-in-picture"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &color,
                    resolve_target: None,
                    depth_slice: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                // Reversed depth: nearer is greater, so empty is 0.
                depth_stencil_attachment: Some(crate::main_target::attachment(
                    &slot.depth,
                    wgpu::LoadOp::Clear(0.0),
                    wgpu::StoreOp::Discard,
                )),
                ..Default::default()
            });
            if drawn {
                slot.primitives.draw_through(&mut pass, &mut 0, STAGES - 1);
            }
            drop(pass);
            self.pips.slots[index] = Some(slot);
        }
    }

    fn new_pip_slot(
        &self,
        device: &wgpu::Device,
        size: [u32; 2],
        primitives: Option<WorldPrimitives>,
    ) -> Slot {
        // shortcut: the picture is premultiplied by the blend into the cleared texture and the HUD
        // blends it as straight alpha, so a translucent edge draws a little dark; plain opaque
        // drawing is exact. Upgrade with a premultiplied picture pipeline if mods need soft edges.
        let format = wgpu::TextureFormat::Rgba8Unorm;
        let texture = texture(
            device,
            size,
            format,
            wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
        );
        let depth = self::texture(
            device,
            size,
            crate::main_target::format(),
            wgpu::TextureUsages::RENDER_ATTACHMENT,
        )
        .create_view(&Default::default());
        let view = texture.create_view(&Default::default());
        let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            address_mode_u: wgpu::AddressMode::ClampToEdge,
            address_mode_v: wgpu::AddressMode::ClampToEdge,
            ..Default::default()
        });
        let entry = |binding, resource| wgpu::BindGroupEntry { binding, resource };
        let group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("GUI picture-in-picture"),
            layout: &self.layout,
            entries: &[
                entry(0, self.uniform.as_entire_binding()),
                entry(1, wgpu::BindingResource::TextureView(&view)),
                entry(2, wgpu::BindingResource::Sampler(&sampler)),
                entry(3, wgpu::BindingResource::TextureView(&self.atlas_view)),
                entry(4, wgpu::BindingResource::Sampler(&sampler)),
                entry(5, wgpu::BindingResource::Sampler(&sampler)),
                entry(6, wgpu::BindingResource::TextureView(&self.atlas_view)),
            ],
        });
        Slot {
            size,
            texture,
            depth,
            group,
            primitives: primitives.unwrap_or_else(|| WorldPrimitives::new(device, (format, false))),
        }
    }

    /// The group of the element picture `id` names, when this frame drew it.
    pub(super) fn pip_group(&self, id: u64) -> Option<&wgpu::BindGroup> {
        let index = usize::try_from(id.checked_sub(ID_BASE)?).ok()?;
        Some(&self.pips.slots.get(index)?.as_ref()?.group)
    }
}

fn batch_of(draw: &PipDraw) -> Batch<'_> {
    Batch {
        quads: &draw.quads,
        quads_through: &draw.quads_through,
        lines: &draw.lines,
        lines_through: &draw.lines_through,
        ..Default::default()
    }
}
