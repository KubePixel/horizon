//! The main render target's depth format and what mods ask of it
//! (`Hooks::configure_main_render_target`, NeoForge's `ConfigureMainRenderTargetEvent`).
//!
//! Registration publishes the mods' requests once at startup, before the renderer allocates
//! anything. [`depth_format`] is the decision: the stencil format when a mod asked and the device
//! has it, vanilla's `Depth32Float` otherwise, so with no request nothing changes.
//!
//! Status: the decision, the request route and mod pipelines' stencil state are built and tested;
//! the renderer's own consumers of the main depth (about 55 passes attaching it, 80 pipelines,
//! sampled views needing the depth-only aspect, depth copies, shader-pack and post targets) still
//! assume `Depth32Float`, so [`format`] reports it until they follow. `docs/design/mod-api/
//! main-target-config.md` lists what remains; making [`format`] return [`depth_format`] of the
//! device is the last step once they do.
use mod_api::MainTargetRequest;
use std::sync::OnceLock;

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

/// The depth format the renderer's main target has now.
// shortcut: the renderer's consumers still assume Depth32Float, upgrade to `depth_format` of the
// device once they follow the format.
pub fn format() -> wgpu::TextureFormat {
    PLAIN_DEPTH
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
