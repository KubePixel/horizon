//! The `block_aux_light` hook: declarations the mod API generator reads (see `hooks/mod.rs`).

pub trait Hooks {
    /// The extra block light the mod block entity at `pos` gives off without changing its blockstate
    /// (NeoForge's `IBlockGetterExtension.getAuxLightManager`, both forms): set `event.level` to
    /// `Some(0..=15)`; empty or 0 is none. Asked on the client thread at the end of the tick, like
    /// `block_model_data`, once for each copy that asked with `request_model_data_update` (and when
    /// its update tag arrives); a changed answer relights the column and the ones beside it, an
    /// equal one nothing. The client's light engine emits the larger of it and the state's own
    /// light at the cell (`Chunk::aux_emission`), so walls stop it exactly as a block light is
    /// stopped, and the mesher, brightness reads on this client and mob spawning checks on it see
    /// it. It is client light only: not saved, not sent to the server (a server's spawn checks
    /// do not see it). A level above 15 is clamped. Client-side.
    #[hook(
        side = "client",
        contract = "replace",
        out = "level",
        scope = "block_entity",
        key = "block",
        neoforge = "IBlockGetterExtension.getAuxLightManager"
    )]
    fn block_aux_light();
}
