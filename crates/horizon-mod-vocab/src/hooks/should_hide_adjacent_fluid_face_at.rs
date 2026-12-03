//! The `should_hide_adjacent_fluid_face_at` hook: declarations the mod API generator reads (see `hooks/mod.rs`).

pub trait Hooks {
    /// The positional form of `should_hide_adjacent_fluid_face` (`IBlockExtension.shouldHideAdjacentFluidFace`
    /// with its `level` and `pos`): whether the block `state` at `pos` hides the face a fluid beside it draws
    /// toward it; set `event.hidden`, which starts with the answer the per-state hook gave.
    /// `event.direction` points from the fluid to the block. Asked on the client thread for every fluid and
    /// direction, in the same passes and stored and read the same way as `should_display_fluid_overlay_at`.
    /// Vanilla's same-fluid and occlusion tests still apply first. With no part answering, nothing is asked,
    /// stored or captured. Diverges from upstream: new hook.
    #[hook(
        side = "client",
        contract = "collect",
        out = "hidden",
        scope = "block",
        key = "state",
        neoforge = "IBlockExtension.shouldHideAdjacentFluidFace"
    )]
    fn should_hide_adjacent_fluid_face_at();
}
