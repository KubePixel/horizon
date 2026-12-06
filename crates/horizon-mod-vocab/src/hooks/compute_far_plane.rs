//! The `compute_far_plane` hook: declarations the mod API generator reads (see `hooks/mod.rs`).

pub trait Hooks {
    /// World far plane in blocks (`zFar` of `Camera.setupPerspective`, vanilla's `Camera.depthFar`),
    /// after the engine computed it from render and cloud distance and before the projection is
    /// built. Answers `GameRenderer.getDepthFar`, which 26.3 does not have as a method.
    /// Only finite values above the 0.05 near plane replace the computed far plane. Very large
    /// values are fine: depth is reversed-Z and the fog distances do not read the far plane.
    #[hook(
        side = "client",
        contract = "listen",
        neoforge = "none (Horizon-only; Camera.setupPerspective's zFar has no NeoForge event)"
    )]
    fn compute_far_plane();
}
