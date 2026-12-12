//! The `modify_baked_item_model` hook: declarations the mod API generator reads (see `hooks/mod.rs`).

pub trait Hooks {
    /// Inspect an item model's freshly baked quads and add quads to it, such as an emissive
    /// overlay drawn at full light. Called for each item model id (`minecraft:item/stick`) when
    /// the client bakes it for the current resources: when a stack first draws it, or ahead on a
    /// worker for a pack's own models, and before any stack draws it. Later listeners see earlier
    /// additions. Every hand, GUI, dropped and framed drawing of that model then has the added
    /// quads, after the model's own. Client-native, without a live client host; a model may be
    /// asked more than once if two threads bake it at the same time.
    ///
    /// `event.quads.set_light(index, [15, 15])` draws one of the model's quads full-bright instead,
    /// as vanilla's `ItemRenderer.renderQuadList` given `0xF000F0` for that quad (an emissive layer).
    ///
    /// Not on wasm: the quads are a short-lived borrow of native renderer data.
    #[hook(
        side = "client",
        contract = "listen",
        context = "registration",
        target = "horizon_client_lib::item_render::baked_quads::native_modify_baked_item_model",
        neoforge = "ModelEvent.ModifyBakingResult (item model bake-time subset)"
    )]
    fn modify_baked_item_model();
}
