//! The `block_animate_tick` hook: declarations the mod API generator reads (see `hooks/mod.rs`).

pub trait Hooks {
    /// The client's random display tick picked the block `state` at `pos` (vanilla's
    /// `Block.animateTick` of any block, vanilla's included: `BaseFireBlock`, `CampfireBlock`,
    /// `LeavesBlock` and the rest, which Fabric mods such as Subtle Effects, Particular and Falling
    /// Leaves patch with Mixin). Cancel (return `Flow::Cancel`) to keep the block's own display
    /// effects out this pick: its particles and ambient sounds (fire's sound and smoke, a
    /// campfire's crackle and sparks, leaves' drips and falling leaves). The fluid in the cell, a
    /// resource pack's block emitters and the biome's ambient particles still run. Asked before the
    /// block's own effects on every loaded pick of `ClientLevel.animateTick` (667 within 15 blocks
    /// and 667 within 31 of the player each tick) and of a mod screen's scene; a later mod is not
    /// asked once one cancelled. It runs inside the display tick with no `Host`, so keep it cheap;
    /// to add particles of your own at a block, attach a block part with `animate_tick` to it (any
    /// block, vanilla's too), which is told the level's picks after the tick with a `ClientHost`.
    /// Client-side.
    #[hook(
        side = "client",
        contract = "cancel",
        out = "cancel",
        target = "horizon_client_lib::animate_tick::native_block_animate_tick",
        neoforge = "none (vanilla Block.animateTick; NeoForge adds no event for it)"
    )]
    fn block_animate_tick();
}
