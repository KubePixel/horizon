//! The `block_aux_light` hook: declarations the mod API generator reads (see `hooks/mod.rs`).

pub trait Hooks {
    /// The extra block light the mod block entity at `pos` gives off without changing its blockstate
    /// (NeoForge's `IBlockGetterExtension.getAuxLightManager`, both forms): set `event.level` to
    /// `Some(0..=15)`; empty or 0 is none. Asked on the client thread at the end of the tick, like
    /// `block_model_data`, once for each copy that asked with `request_model_data_update` (and when
    /// its update tag arrives); a changed answer remeshes the 26 sections around, an equal one
    /// nothing. The mesher reads it from the snapshot its job captured at dispatch and lights the
    /// cells around the position as a block light of that level would, falling off one level a
    /// block through open cells (a light source farther than the section's own surroundings is
    /// spread without being blocked by walls). It is a client rendering light only: not saved, not
    /// sent to the server, and the light engine, mob spawning and `LevelRef::brightness` do not see
    /// it. A level above 15 is clamped. Client-side.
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
