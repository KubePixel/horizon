//! The `register_face_hiders` hook: declarations the mod API generator reads (see `hooks/mod.rs`).

pub trait Hooks {
    /// Native `hidesNeighborFace` and `supportsExternalFaceHiding` for blocks (see
    /// `docs/design/mod-api/model-data.md`): `register(blocks, hider)` with a `FaceHider`. The mesher
    /// asks it on the meshing workers, for a face of a neighbour that accepts external hiding
    /// beside one of these blocks, after its own culling tests: it can hide more, never show.
    /// `FaceHider::pure_by_state` true lets the mesher remember answers per distinct states and
    /// direction; otherwise each face is asked, up to 20,000 asks a section (past that the faces
    /// show, logged once). A hider that panics is disabled. Not on wasm: a worker callback
    /// cannot call into a wasm instance; use `register_face_hiding`.
    #[hook(
        side = "client",
        contract = "listen",
        context = "registration",
        neoforge = "IBlockExtension.hidesNeighborFace (native form)"
    )]
    fn register_face_hiders();
}
