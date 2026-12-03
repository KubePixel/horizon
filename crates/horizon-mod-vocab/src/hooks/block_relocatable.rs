//! The `block_relocatable` hook: declarations the mod API generator reads (see `hooks/mod.rs`).

pub trait Hooks {
    /// May the block `state` at `pos` be taken out of the level and moved as it is, keeping its
    /// block entity: lifted into a moving structure (`level.assemble_structure`)? `relocatable`
    /// starts true; set it false to keep the block where it is (a multiblock's part, a block whose
    /// data names its position), and the whole assembly is refused as `Unsupported` at that
    /// cell, before any block moves. Asked once per cell of an assembly, on the server, and for
    /// each block a piston's structure takes in (`PistonBaseBlock.isPushable`, after the push
    /// reaction): `false` keeps that block in place and refuses the push. The level is
    /// read-only. Contract 2: the part's level argument is the owning level (it was a `Host`),
    /// so pistons can ask in their own level's step.
    #[hook(
        side = "server",
        contract = "listen",
        version = 2,
        scope = "block",
        key = "state",
        target = "horizon_client::game::native_hooks::block_relocatable::GameLevel<'_>::native_block_relocatable",
        neoforge = "IBlockExtension.getRelocability"
    )]
    fn block_relocatable();
}
