//! The `render_entity_models` hook: declarations the mod API generator reads (see `hooks/mod.rs`).

pub trait Hooks {
    /// The models a vanilla entity is about to draw this frame, each as vanilla submits it
    /// (`SubmitNodeCollection.submitModel` and `submitModelPart`, drawn by
    /// `ModelFeatureRenderer.renderModel` and `ModelPartFeatureRenderer.render`): asked once a
    /// frame for each mob and player in view, this window's own in third person included, after
    /// `render_worn_equipment`, and for the ender dragon (`EnderDragonRenderer.submit`: its body,
    /// then its eyes) and each end crystal (`EndCrystalRenderer.submit`). `entity` is its network
    /// id and `kind` its type (`minecraft:zombie`). `models` holds a mob's body first (present even
    /// while the body is invisible and not drawn), then its layers in draw order (a sheep's wool,
    /// a spider's eyes, a mob's armour pieces); a player's worn armour, cape, held items and the
    /// mods' layers are not in it. Each [`ModelSubmit`](mod_api::ModelSubmit) can take another
    /// texture, colour or render type, gain an emissive pass, or be canceled. A changed draw is
    /// made on the CPU. Fabric mods (Entity Texture Features, Entity Model Features, Fusion,
    /// shoulder-surfing transparency) mixin into those vanilla members; neither NeoForge nor
    /// Fabric has an event here. Client-side.
    #[hook(
        side = "client",
        contract = "listen",
        neoforge = "none (vanilla SubmitNodeCollection.submitModel)"
    )]
    fn render_entity_models();
}
