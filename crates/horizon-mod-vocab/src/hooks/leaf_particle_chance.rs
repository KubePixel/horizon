//! The `leaf_particle_chance` hook: declarations the mod API generator reads (see `hooks/mod.rs`).

pub trait Hooks {
    /// The chance that the leaves `state` at `pos` drop a falling-leaf particle on this display
    /// tick pick (vanilla's `LeavesBlock.makeFallingLeavesParticles`, in 26.3
    /// `FallingParticlesLeavesBlock`; Fabric mods such as Falling Leaves and Subtle Effects patch the
    /// chance with Mixin). `chance` comes in as the block's own (0.01 for most leaves, 0.1 for
    /// cherry, 0.02 for pale oak) and the leaf drops when the client's random float is below it:
    /// raise it for more leaves, set 0 for none. Asked once a pick that lands on leaves with a
    /// falling-leaf particle (not spruce), before the random is drawn; the leaf still needs a
    /// block below that is not sturdy. A mod adds particles of its own through `animate_tick`.
    /// It is given the client's loop `context` and takes no `Host`; it runs inside the display
    /// tick, so keep it cheap. Not asked on a server. Client-side.
    #[hook(
        side = "client",
        contract = "listen",
        context = "loop",
        cancellable = false,
        target = "horizon_client_lib::animate_tick::native_leaf_particle_chance",
        neoforge = "none (vanilla LeavesBlock.makeFallingLeavesParticles; NeoForge adds no event or extension for it)"
    )]
    fn leaf_particle_chance();
}
