//! The `block_relocatable` hook: declarations the mod API generator reads (see `hooks/mod.rs`).

pub trait Hooks {
    /// May the block `state` at `pos` be taken out of the level and moved as it is, keeping its
    /// block entity: lifted into a moving structure (`level.assemble_structure`)? `relocatable`
    /// starts true; set it false to keep the block where it is (a multiblock's part, a block whose
    /// data names its position), and the whole assembly is refused as `Unsupported` at that
    /// cell, before any block moves. Asked once per cell of an assembly, on the server. The host
    /// is read-only. Pistons cannot ask it (it takes a `Host`, a piston's step has only its level): they ask `block_relocatable_in_level`, which the assembly asks first.
    #[hook(
        side = "server",
        contract = "listen",
        scope = "block",
        key = "state",
        host = "read",
        neoforge = "IBlockExtension.getRelocability"
    )]
    fn block_relocatable();
}
