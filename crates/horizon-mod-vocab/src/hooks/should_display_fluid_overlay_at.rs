//! The `should_display_fluid_overlay_at` hook: declarations the mod API generator reads (see `hooks/mod.rs`).

pub trait Hooks {
    /// The positional form of `should_display_fluid_overlay` (`IBlockExtension.shouldDisplayFluidOverlay`
    /// with its `level` and `pos`): whether a fluid's side beside the block `state` at `pos` uses the fluid's
    /// overlay sprite; set `event.overlay`, which starts with the answer the per-state hook and vanilla's test
    /// gave. Asked on the client thread, never on a meshing worker, for every fluid at the end of the tick
    /// for a position that asked with `request_model_data_update`, and automatically for a position whose
    /// block now has a part answering this hook (when it is written and when its chunk loads). The answers
    /// are stored per position, in the same copy-on-write per-section store as model data, and a changed
    /// answer remeshes the sections that can show it; the meshing job captures them at dispatch and the fluid
    /// mesher reads them in place of the per-state answer. `event.fluid` is the fluid as the per-state hook
    /// asks it. With no part answering, nothing is asked, stored or captured. Diverges from upstream: new hook.
    #[hook(
        side = "client",
        contract = "collect",
        out = "overlay",
        scope = "block",
        key = "state",
        neoforge = "IBlockExtension.shouldDisplayFluidOverlay"
    )]
    fn should_display_fluid_overlay_at();
}
