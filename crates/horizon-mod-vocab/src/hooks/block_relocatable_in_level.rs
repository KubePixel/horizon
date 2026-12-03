//! The `block_relocatable_in_level` hook: declarations the mod API generator reads (see `hooks/mod.rs`).

pub trait Hooks {
    /// May the block `state` at `pos` be moved as it is (`IBlockExtension.getRelocability`)? The
    /// level-host form of `block_relocatable`, asked where a piston's structure takes a block in
    /// (`PistonBaseBlock.isPushable`, after the push reaction, on the server) and first at each
    /// cell of a moving structure's assembly, which then also asks `block_relocatable`.
    /// `relocatable` starts true; set it false to keep the block where it is and refuse the push.
    /// The level is read-only. With no part attached to the state, the cost is one table lookup.
    /// Diverges from upstream: new hook.
    #[hook(
        side = "server",
        contract = "listen",
        scope = "block",
        key = "state",
        target = "horizon_client::game::native_hooks::block_relocatable_in_level::GameLevel<'_>::native_block_relocatable_in_level",
        neoforge = "IBlockExtension.getRelocability"
    )]
    fn block_relocatable_in_level();
}
