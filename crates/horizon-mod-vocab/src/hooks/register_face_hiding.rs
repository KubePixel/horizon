//! The `register_face_hiding` hook: declarations the mod API generator reads (see `hooks/mod.rs`).

pub trait Hooks {
    /// Blocks that hide faces of their neighbours, by rule (NeoForge's
    /// `IBlockExtension.hidesNeighborFace` and `supportsExternalFaceHiding`, pure-by-state form; see
    /// `docs/design/mod-api/model-data.md`): push a `FaceHidingRule` per block. `hides` lists the
    /// blocks whose face toward this block it hides, `sides` which of its sides do (bit per
    /// direction, 0x3F for all), and `accepts_external` false lets no neighbour hide this block's own
    /// faces. A hidden face is only left out of the mesh: occlusion, light and section visibility
    /// are unchanged, and it composes with every other culling rule (it can hide more, never
    /// show). The rules become a table the mesher reads, so it works for wasm mods too; a block's
    /// answer that depends on the position or its neighbours uses `register_face_hiders`
    /// (native). Asked once at start, on the client, before resources load. An unknown block is
    /// logged and left out. With no rule, meshing is unchanged.
    #[hook(
        side = "client",
        contract = "collect",
        out = "rules",
        context = "registration",
        neoforge = "IBlockExtension.hidesNeighborFace, IBlockExtension.supportsExternalFaceHiding, IBlockStateExtension.hidesNeighborFace, IBlockStateExtension.supportsExternalFaceHiding"
    )]
    fn register_face_hiding();
}
