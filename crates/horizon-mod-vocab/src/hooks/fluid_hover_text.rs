//! The `fluid_hover_text` hook: declarations the mod API generator reads (see `hooks/mod.rs`).

pub trait Hooks {
    /// NeoForge's `IFluidExtension.appendHoverText`: a fluid's own lines in its tooltip. Add lines
    /// to `lines`, which arrives empty, each with a colour as `rgba` packs it (`u32::MAX` keeps
    /// the text's own); they follow the game's lines (the name, the amount in millibuckets and,
    /// with F3+H, the id) and come before [`Hooks::fluid_tooltip`]'s global edit, which sees the
    /// whole list. `stack` is the drawn fluid. Only the `FluidPart`s attached to `fluid` are
    /// asked, each frame the tooltip shows. Client-side.
    #[hook(
        side = "client",
        contract = "collect",
        out = "lines",
        scope = "fluid",
        key = "fluid",
        neoforge = "IFluidExtension.appendHoverText"
    )]
    fn fluid_hover_text(fluid: &str, stack: &FluidStack, lines: &mut Vec<(Text, u32)>);
}
