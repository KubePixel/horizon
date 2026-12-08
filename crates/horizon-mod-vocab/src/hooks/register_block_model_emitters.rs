//! The `register_block_model_emitters` hook: declarations the mod API generator reads (see `hooks/mod.rs`).

pub trait Hooks {
    /// Native quads made while a block meshes (Fabric's `FabricBlockStateModelPart.emitQuads`
    /// with a `QuadEmitter`): `register(blocks, emitter)` with a `BlockModelEmitter`, whose
    /// `emit(quads, pos, state)` adds the block's quads for its position and state, reading the
    /// level, and answers whether its baked model quads are drawn too. Asked on the meshing
    /// workers each time the block's section meshes; it keeps no mutable state and gets no
    /// `Host`. An emitter that panics is asked no more and the block draws its baked quads.
    /// Not on wasm: a worker callback cannot call into a wasm instance; use
    /// `add_section_geometry`. Asked once at start on the client, before resources load.
    #[hook(side = "client", contract = "listen", context = "registration")]
    fn register_block_model_emitters();
}
