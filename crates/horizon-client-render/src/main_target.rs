//! The main render target's depth format and what mods ask of it
//! (`Hooks::configure_main_render_target`, NeoForge's `ConfigureMainRenderTargetEvent`).
//!
//! Registration publishes the mods' requests once at startup, before the renderer allocates
//! anything. [`depth_format`] is the decision: the stencil format when a mod asked and the device
//! has it, vanilla's `Depth32Float` otherwise, so with no request nothing changes.
//!
//! Status: [`format`] follows the device: [`device_opened`] records what the device was opened
//! with, and every consumer of the main depth (textures, passes, pipelines, sampled views) asks
//! this module for the format, the stencil operations and the sampling aspect.
use mod_api::MainTargetRequest;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, Ordering};

/// The depth format of a main target with no stencil: vanilla's.
pub const PLAIN_DEPTH: wgpu::TextureFormat = wgpu::TextureFormat::Depth32Float;
/// The depth-stencil format a requested stencil uses: float depth like [`PLAIN_DEPTH`], so depth
/// precision and the reversed-Z convention stay the same. Needs
/// [`wgpu::Features::DEPTH32FLOAT_STENCIL8`].
pub const STENCIL_DEPTH: wgpu::TextureFormat = wgpu::TextureFormat::Depth32FloatStencil8;

static REQUESTED: OnceLock<bool> = OnceLock::new();

/// Publish the mods' requests once at startup. A later call keeps the first.
pub fn register(requests: &[MainTargetRequest]) {
    let stencil = requests
        .iter()
        .any(|request| matches!(request, MainTargetRequest::Stencil));
    if REQUESTED.set(stencil).is_err() {
        log::warn!("Main target requests already registered; keeping the first");
    }
}

/// Whether any mod asked for a stencil buffer.
pub fn stencil_requested() -> bool {
    REQUESTED.get().copied().unwrap_or(false)
}

/// The depth format the main target should have for a request and a device.
pub fn depth_format(stencil_requested: bool, features: wgpu::Features) -> wgpu::TextureFormat {
    if stencil_requested && features.contains(wgpu::Features::DEPTH32FLOAT_STENCIL8) {
        STENCIL_DEPTH
    } else {
        PLAIN_DEPTH
    }
}

/// The features a device opened on an adapter with `adapter` features should add for the main
/// depth: the stencil format when a mod asked and the adapter has it, nothing otherwise. Never
/// required, only added.
pub fn wanted_features(adapter: wgpu::Features) -> wgpu::Features {
    if stencil_requested() {
        adapter & wgpu::Features::DEPTH32FLOAT_STENCIL8
    } else {
        wgpu::Features::empty()
    }
}

static STENCIL_ACTIVE: AtomicBool = AtomicBool::new(false);

/// Record the device the renderer will draw with; [`format`] follows it from here on. Called
/// once a device has opened, before anything is allocated on it.
pub fn device_opened(features: wgpu::Features) {
    let stencil = depth_format(stencil_requested(), features).has_stencil_aspect();
    STENCIL_ACTIVE.store(stencil, Ordering::Relaxed);
}

/// The depth format the renderer's main target has now.
pub fn format() -> wgpu::TextureFormat {
    if STENCIL_ACTIVE.load(Ordering::Relaxed) {
        STENCIL_DEPTH
    } else {
        PLAIN_DEPTH
    }
}

/// Whether the main depth has a stencil aspect.
pub fn has_stencil() -> bool {
    format().has_stencil_aspect()
}

/// The aspect a view of the main depth that is sampled or copied uses: the depth plane alone
/// when there is a stencil plane too.
pub fn aspect() -> wgpu::TextureAspect {
    if has_stencil() {
        wgpu::TextureAspect::DepthOnly
    } else {
        wgpu::TextureAspect::All
    }
}

/// A view of the main depth texture `texture` for sampling or copying.
pub fn sampled_view(texture: &wgpu::Texture) -> wgpu::TextureView {
    texture.create_view(&wgpu::TextureViewDescriptor {
        aspect: aspect(),
        ..Default::default()
    })
}

/// The stencil operations that go with `depth` ones over the main depth: none without a stencil
/// aspect; with one, cleared to 0 with a cleared depth, kept with a loaded one, stored as the
/// depth is.
pub fn stencil_for(depth: wgpu::Operations<f32>) -> Option<wgpu::Operations<u32>> {
    has_stencil().then_some(wgpu::Operations {
        load: match depth.load {
            wgpu::LoadOp::Clear(_) => wgpu::LoadOp::Clear(0),
            _ => wgpu::LoadOp::Load,
        },
        store: depth.store,
    })
}

/// The attachment of a pass drawing over the main depth `view` (the full view, not
/// [`sampled_view`]): `load` and `store` for the depth, and with a stencil aspect the stencil
/// follows them (cleared to 0 with a cleared depth, kept with a loaded one).
pub fn attachment(
    view: &wgpu::TextureView,
    load: wgpu::LoadOp<f32>,
    store: wgpu::StoreOp,
) -> wgpu::RenderPassDepthStencilAttachment<'_> {
    let depth = wgpu::Operations { load, store };
    wgpu::RenderPassDepthStencilAttachment {
        view,
        depth_ops: Some(depth),
        stencil_ops: stencil_for(depth),
    }
}

/// A read-only attachment of the main depth: the depth is tested and the stencil left alone.
pub fn read_only(view: &wgpu::TextureView) -> wgpu::RenderPassDepthStencilAttachment<'_> {
    wgpu::RenderPassDepthStencilAttachment {
        view,
        depth_ops: None,
        stencil_ops: None,
    }
}

/// A view of the main depth that a bind group samples: `view` itself without a stencil, its
/// texture's depth plane with one (a view that attaches covers both planes and cannot be
/// sampled).
pub fn sampled(view: &wgpu::TextureView) -> std::borrow::Cow<'_, wgpu::TextureView> {
    if has_stencil() {
        std::borrow::Cow::Owned(sampled_view(view.texture()))
    } else {
        std::borrow::Cow::Borrowed(view)
    }
}

/// Whether a pipeline declaring stencil state can draw over a main depth of `main_depth`, or
/// the clear reason it cannot.
pub fn check_stencil(
    declares_stencil: bool,
    main_depth: wgpu::TextureFormat,
) -> Result<(), String> {
    if !declares_stencil || main_depth.has_stencil_aspect() {
        return Ok(());
    }
    Err(if stencil_requested() {
        "it declares stencil state, but the main target has no stencil: a mod asked for it, yet \
         this renderer or device cannot give the main target a stencil buffer"
    } else {
        "it declares stencil state, but no mod asked for the main target's stencil \
         (Hooks::configure_main_render_target with MainTargetRequest::Stencil)"
    }
    .to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_format_switches_only_when_requested_and_supported() {
        let with = wgpu::Features::DEPTH32FLOAT_STENCIL8;
        let without = wgpu::Features::empty();
        assert_eq!(depth_format(false, with), PLAIN_DEPTH);
        assert_eq!(depth_format(false, without), PLAIN_DEPTH);
        assert_eq!(depth_format(true, without), PLAIN_DEPTH);
        assert_eq!(depth_format(true, with), STENCIL_DEPTH);
        assert!(STENCIL_DEPTH.has_stencil_aspect() && !PLAIN_DEPTH.has_stencil_aspect());
    }

    #[test]
    fn without_a_request_the_main_target_is_unchanged() {
        assert!(!stencil_requested());
        assert_eq!(format(), PLAIN_DEPTH);
    }

    #[test]
    fn stencil_state_is_refused_clearly_unless_the_main_target_has_stencil() {
        assert_eq!(check_stencil(false, PLAIN_DEPTH), Ok(()));
        assert_eq!(check_stencil(true, STENCIL_DEPTH), Ok(()));
        let refused = check_stencil(true, PLAIN_DEPTH).unwrap_err();
        assert!(refused.contains("no mod asked"), "{refused}");
    }
}
