//! Special item model renderers, as a client mod registers them in
//! `register_special_model_renderer` (NeoForge's `RegisterSpecialModelRendererEvent` and
//! vanilla's `SpecialModelRenderer`).
//!
//! A renderer draws every `minecraft:special` item model whose `model` object has its type
//! (`mymod:skillet`). Its geometry is resource models: from the stack, the renderer answers which
//! models draw, each posed and tinted, and the game draws them as it draws any item model, with
//! the special model's `base` display transforms, particle and GUI light.
use crate::wire::{Reader, Wire, WireError, Writer};
use crate::{BlockEntityDrawContext, ClientHost, ItemDisplayContext, ItemStack, Tag};
use std::{collections::BTreeMap, sync::Arc};

/// A per-layer item display transform (rotation in degrees, translation in blocks, scale),
/// matching a model JSON `display` entry (`ItemTransform`).
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, horizon_mod_api_macros::Wire)]
pub struct ItemModelTransform {
    /// Euler rotation in degrees `[x, y, z]`.
    pub rotation: [f32; 3],
    /// Translation in blocks `[x, y, z]`.
    pub translation: [f32; 3],
    /// Scale factors `[x, y, z]`.
    pub scale: [f32; 3],
}

impl ItemModelTransform {
    /// Identity display transform (no rotation, no translation, unit scale).
    pub const IDENTITY: Self = Self {
        rotation: [0.0; 3],
        translation: [0.0; 3],
        scale: [1.0; 3],
    };

    /// A display transform with the given rotation (degrees), translation (blocks), and scale.
    pub const fn new(rotation: [f32; 3], translation: [f32; 3], scale: [f32; 3]) -> Self {
        Self {
            rotation,
            translation,
            scale,
        }
    }
}

/// What a [`SpecialModelRenderer`]'s answer depends on, choosing its caching policy.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, horizon_mod_api_macros::Wire)]
pub enum SpecialModelContext {
    /// Answer depends only on stack and model configuration; cached across frames while the
    /// stack is unchanged (the default).
    #[default]
    Stack,
    /// Answer depends on per-frame state (such as animation time); re-extracted on each frame.
    Frame,
}

impl SpecialModelContext {
    /// Stack-only caching policy (alias for [`Self::Stack`]).
    pub const STACK: Self = Self::Stack;
    /// Per-frame extraction policy (alias for [`Self::Frame`]).
    pub const FRAME: Self = Self::Frame;
}

/// One resource model a special model renderer draws.
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, horizon_mod_api_macros::Wire)]
pub struct SpecialModelPart {
    /// The model's id (`mymod:item/skillet_pan`), a model file of the packs.
    pub model: String,
    /// Where it is drawn: a row-major 3×4 affine transform in the special model's space, in
    /// blocks with the origin at the model's corner (a model element's coordinates over 16).
    pub transform: [f32; 12],
    /// ARGB per tint index, as an item model's `tints`: a quad with a tint index past them, or
    /// none, draws white.
    pub tints: Vec<u32>,
    /// Optional per-layer item display transform; when `None`, inherits the special model's
    /// `base` display transform for the active display context.
    pub item_transform: Option<ItemModelTransform>,
}

impl SpecialModelPart {
    /// The identity transform.
    pub const IDENTITY: [f32; 12] = [1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0];

    /// `model` where the special model is, untinted.
    pub fn new(model: impl Into<String>) -> Self {
        Self {
            model: model.into(),
            transform: Self::IDENTITY,
            tints: Vec::new(),
            item_transform: None,
        }
    }

    /// The part drawn under `transform` (row-major 3×4 affine).
    pub fn with_transform(mut self, transform: [f32; 12]) -> Self {
        self.transform = transform;
        self
    }

    /// The part moved by `by`, in blocks, after its transform.
    pub fn translated(mut self, by: [f32; 3]) -> Self {
        self.transform[3] += by[0];
        self.transform[7] += by[1];
        self.transform[11] += by[2];
        self
    }

    /// The part tinted per tint index (ARGB).
    pub fn with_tints(mut self, tints: Vec<u32>) -> Self {
        self.tints = tints;
        self
    }

    /// Gives this part its own item display transform instead of inheriting the base model's.
    pub fn with_item_transform(mut self, item_transform: ItemModelTransform) -> Self {
        self.item_transform = Some(item_transform);
        self
    }
}

/// One rendered layer of a special item model, optionally owning its own item display transform.
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, horizon_mod_api_macros::Wire)]
pub struct ItemModelLayer {
    /// The model's id (`mymod:item/skillet_pan`), a model file of the packs.
    pub model: String,
    /// Row-major 3×4 affine transform in the special model's space.
    pub transform: [f32; 12],
    /// ARGB per tint index.
    pub tints: Vec<u32>,
    /// Optional per-layer item display transform; when `None`, inherits the special model's
    /// `base` display transform for the active display context.
    pub item_transform: Option<ItemModelTransform>,
}

impl ItemModelLayer {
    /// `model` where the special model is, untinted and inheriting the base display transform.
    pub fn new(model: impl Into<String>) -> Self {
        Self {
            model: model.into(),
            transform: SpecialModelPart::IDENTITY,
            tints: Vec::new(),
            item_transform: None,
        }
    }

    /// The layer drawn under `transform` (row-major 3×4 affine).
    pub fn with_transform(mut self, transform: [f32; 12]) -> Self {
        self.transform = transform;
        self
    }

    /// The layer moved by `by`, in blocks, after its transform.
    pub fn translated(mut self, by: [f32; 3]) -> Self {
        self.transform[3] += by[0];
        self.transform[7] += by[1];
        self.transform[11] += by[2];
        self
    }

    /// The layer tinted per tint index (ARGB).
    pub fn with_tints(mut self, tints: Vec<u32>) -> Self {
        self.tints = tints;
        self
    }

    /// Gives this layer its own item display transform instead of inheriting the base model's.
    pub fn with_item_transform(mut self, item_transform: ItemModelTransform) -> Self {
        self.item_transform = Some(item_transform);
        self
    }
}

impl From<SpecialModelPart> for ItemModelLayer {
    fn from(part: SpecialModelPart) -> Self {
        Self {
            model: part.model,
            transform: part.transform,
            tints: part.tints,
            item_transform: part.item_transform,
        }
    }
}

/// The most parts one answer of a special model renderer may have: more refuse it.
pub const MAX_SPECIAL_MODEL_PARTS: usize = 256;

/// A mod's special model renderer: vanilla's `SpecialModelRenderer`, held by the game for every
/// special model of the type it is registered for. Models of a type share one renderer, so what
/// differs between them comes from the model object (`config`) and the stack.
/// Renderer answers depend only on stack and configuration. Host-state changes do not invalidate a continuously drawn unchanged stack. Answers drop after all views stop drawing the stack or resources reload.
pub trait SpecialModelRenderer: Send + Sync + 'static {
    /// `extractArgument` and `submit` in one: the models to draw for `stack`, in order, from the
    /// special model's `model` object (`config`, its JSON as NBT, converted once at load). Asked
    /// on the client's main thread when an item of such a model is drawn and its stack differs
    /// from the last one this model was asked about: an unchanged stack is asked once, however
    /// many frames draw it. Every display context (a hand, a screen, the ground, a frame, a head)
    /// draws the same answer, under the `base` model's display transforms. Diverges: vanilla's
    /// renderer submits geometry; Horizon's answers resource models, so geometry stays in the
    /// packs.
    ///
    /// An `Err`, a panic, a wasm call that is refused or traps, more than
    /// [`MAX_SPECIAL_MODEL_PARTS`] parts, and a transform that isn't finite all refuse the answer
    /// whole: the special model draws the missing model, the error is logged once with the type,
    /// and the renderer is asked no more until resources reload. A part naming a model no pack
    /// has refuses the answer too, logged once for the model.
    fn extract(
        &self,
        host: &dyn ClientHost,
        stack: &ItemStack,
        config: &Tag,
    ) -> Result<Vec<SpecialModelPart>, String>;
}

crate::wire::wire_handlers::handler!(dyn SpecialModelRenderer, "SpecialModelRenderer");

/// A mod's special item drawer: what a code-drawn item (GeckoLib's `GeoItemRenderer`, vanilla's
/// `BlockEntityWithoutLevelRenderer`) draws with, for every special model of the type it is
/// registered for (`SpecialModelRenderers::register_drawer`). Where a [`SpecialModelRenderer`]
/// answers resource models, a drawer draws with a [`BlockEntityDrawContext`]: parts trees
/// (`model_part`), quads and cubes, posed and animated each frame.
pub trait SpecialItemDrawer: Send + Sync + 'static {
    /// `SpecialModelRenderer.submit`: draw `stack` with `draw`'s helpers, in the display context
    /// `display` (`Gui`, `FirstPersonRightHand`, `ThirdPersonLeftHand`, `Ground`, `Fixed`,
    /// `Head`, ...). Asked every frame the item is drawn, once for each copy of it: a slot of
    /// the GUI, a hand in first or third person, a dropped item, an item frame, an armour stand
    /// or a mob holding it. `partial` is the frame's partial tick, 0 to 1; `age` the client's
    /// animation clock in ticks with the partial tick (`BlockEntityDrawContext::animation_time`),
    /// whose animations a drawer advances. The pose starts at the special model's own space, as
    /// the game draws a [`SpecialModelRenderer`]'s parts: blocks, the origin at the model's
    /// corner, after the `base` model's `display` transform. Only the pose helpers, `quad`,
    /// `cube`, `model_part`, `set_light` (block light raises a quad's emission) and the clock
    /// reads draw here: `keep`, `spin`, text, blocks, models and fluids draw nothing for an
    /// item. A GUI slot draws the same quads under the GUI's lighting, and the world shades the
    /// quads by the level's light as it shades any item. Diverges: vanilla's `submit` returns
    /// nothing; an `Err`, a panic, and a wasm call that is refused or traps drop what it drew,
    /// log the error once with the type, and ask the drawer no more until resources reload; the
    /// item then draws the missing model.
    fn submit(
        &self,
        stack: &ItemStack,
        display: ItemDisplayContext,
        partial: f32,
        age: f32,
        draw: &mut dyn BlockEntityDrawContext,
    ) -> Result<(), String>;
}

crate::wire::wire_handlers::handler!(dyn SpecialItemDrawer, "SpecialItemDrawer");

/// The special model renderer registry `register_special_model_renderer` hands out: NeoForge's
/// `RegisterSpecialModelRendererEvent`.
pub trait SpecialModelRenderers {
    /// `register(location, codec)` for a code-drawn type: `drawer` draws every special model of
    /// the type `kind` (`mymod:geo_item`). The same type registered again, as a renderer or a
    /// drawer, replaces the earlier registration, whichever mod made it.
    fn register_drawer(&mut self, kind: String, drawer: Arc<dyn SpecialItemDrawer>);

    /// `register(location, codec)`: `renderer` draws every special model of the type `kind`
    /// (`mymod:skillet`), vanilla's types included. A later registration of a type replaces the
    /// earlier one, whichever mod made it, as in NeoForge; the game logs both mods' ids. An id
    /// that is not `<namespace>:<path>` is logged and left out.
    fn register(&mut self, kind: String, renderer: Arc<dyn SpecialModelRenderer>);

    /// Like [`Self::register`], choosing the renderer's caching policy (`context`):
    /// [`SpecialModelContext::STACK`] caches answers across frames while the stack is unchanged;
    /// [`SpecialModelContext::FRAME`] re-extracts on every frame.
    fn register_with_context(
        &mut self,
        kind: String,
        context: SpecialModelContext,
        renderer: Arc<dyn SpecialModelRenderer>,
    );
}

// no wire: a report the game logs at registration; it holds `&'static` mod ids and never crosses to a guest.
/// A registration that replaced an earlier one of the same type.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct ReplacedSpecialModelRenderer {
    /// The type.
    pub kind: String,
    /// The mod that registered it first, when a mod's dispatch did.
    pub earlier: Option<&'static str>,
    /// The mod whose registration stays.
    pub later: Option<&'static str>,
}

// no wire: process-local listener or callback storage; trait objects are invoked through host dispatch, not serialized.
/// The game's [`SpecialModelRenderers`]: the registrations by type.
#[derive(Default)]
// exhaustive: its fields are private; the game builds it
pub struct SpecialModelRendererRegistry {
    renderers: BTreeMap<
        String,
        (
            Option<&'static str>,
            SpecialModelContext,
            Arc<dyn SpecialModelRenderer>,
        ),
    >,
    drawers: BTreeMap<String, (Option<&'static str>, Arc<dyn SpecialItemDrawer>)>,
    replaced: Vec<ReplacedSpecialModelRenderer>,
    initial: Vec<(String, Option<&'static str>)>,
}

impl SpecialModelRendererRegistry {
    /// Notes that `kind` is registered by `later`, and what it replaces.
    fn note(&mut self, kind: &str, earlier: Option<Option<&'static str>>) {
        let later = crate::content::crash::current_native_mod();
        match earlier {
            Some(earlier) => self.replaced.push(ReplacedSpecialModelRenderer {
                kind: kind.to_owned(),
                earlier,
                later,
            }),
            None => self.initial.push((kind.to_owned(), later)),
        }
    }
}

impl SpecialModelRenderers for SpecialModelRendererRegistry {
    fn register(&mut self, kind: String, renderer: Arc<dyn SpecialModelRenderer>) {
        self.register_with_context(kind, SpecialModelContext::STACK, renderer);
    }

    fn register_with_context(
        &mut self,
        kind: String,
        context: SpecialModelContext,
        renderer: Arc<dyn SpecialModelRenderer>,
    ) {
        let later = crate::content::crash::current_native_mod();
        let from_drawer = self.drawers.remove(&kind).map(|(owner, _)| owner);
        let from_renderer = self
            .renderers
            .insert(kind.clone(), (later, context, renderer))
            .map(|(owner, _, _)| owner);
        self.note(&kind, from_drawer.or(from_renderer));
    }
    fn register_drawer(&mut self, kind: String, drawer: Arc<dyn SpecialItemDrawer>) {
        let later = crate::content::crash::current_native_mod();
        let from_renderer = self.renderers.remove(&kind).map(|(owner, _, _)| owner);
        let from_drawer = self
            .drawers
            .insert(kind.clone(), (later, drawer))
            .map(|(owner, _)| owner);
        self.note(&kind, from_renderer.or(from_drawer));
    }
}

impl SpecialModelRendererRegistry {
    /// The first mod registration of each type. The engine uses its own builtin decoder
    /// to distinguish replacement of a game type from a new type, irrespective of namespace.
    pub fn initial_owners(&self) -> impl Iterator<Item = (&str, Option<&'static str>)> {
        self.initial
            .iter()
            .map(|(kind, owner)| (kind.as_str(), *owner))
    }

    /// Each type's renderer, the last registration of a type winning, and the registrations that
    /// replaced an earlier one. The drawers are left out: see [`Self::into_all`].
    pub fn into_renderers(
        self,
    ) -> (
        BTreeMap<String, Arc<dyn SpecialModelRenderer>>,
        Vec<ReplacedSpecialModelRenderer>,
    ) {
        let (renderers, _, replaced) = self.into_all();
        (renderers, replaced)
    }

    /// [`Self::into_renderers`] with the item drawers by type (a type is in one map only).
    #[allow(clippy::type_complexity)]
    pub fn into_all(
        self,
    ) -> (
        BTreeMap<String, Arc<dyn SpecialModelRenderer>>,
        BTreeMap<String, Arc<dyn SpecialItemDrawer>>,
        Vec<ReplacedSpecialModelRenderer>,
    ) {
        let (renderers, drawers, replaced) = self.into_all_with_context();
        let renderers = renderers
            .into_iter()
            .map(|(kind, (_, renderer))| (kind, renderer))
            .collect();
        (renderers, drawers, replaced)
    }

    /// Each type's `(context, renderer)` pair, the last registration of a type winning, and the
    /// registrations that replaced an earlier one. The drawers are left out.
    #[allow(clippy::type_complexity)]
    pub fn into_renderers_with_context(
        self,
    ) -> (
        BTreeMap<String, (SpecialModelContext, Arc<dyn SpecialModelRenderer>)>,
        Vec<ReplacedSpecialModelRenderer>,
    ) {
        let (renderers, _, replaced) = self.into_all_with_context();
        (renderers, replaced)
    }

    /// [`Self::into_renderers_with_context`] with the item drawers by type.
    #[allow(clippy::type_complexity)]
    pub fn into_all_with_context(
        self,
    ) -> (
        BTreeMap<String, (SpecialModelContext, Arc<dyn SpecialModelRenderer>)>,
        BTreeMap<String, Arc<dyn SpecialItemDrawer>>,
        Vec<ReplacedSpecialModelRenderer>,
    ) {
        let renderers = self
            .renderers
            .into_iter()
            .map(|(kind, (_, context, renderer))| (kind, (context, renderer)))
            .collect();
        let drawers = self
            .drawers
            .into_iter()
            .map(|(kind, (_, drawer))| (kind, drawer))
            .collect();
        (renderers, drawers, self.replaced)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Nothing;
    impl SpecialModelRenderer for Nothing {
        fn extract(
            &self,
            _: &dyn ClientHost,
            _: &ItemStack,
            _: &Tag,
        ) -> Result<Vec<SpecialModelPart>, String> {
            Ok(Vec::new())
        }
    }

    /// The last registration of a type wins, vanilla's types included, and each replacement is
    /// reported.
    #[test]
    fn the_last_registration_of_a_type_wins() {
        let last: Arc<dyn SpecialModelRenderer> = Arc::new(Nothing);
        let mut registry = SpecialModelRendererRegistry::default();
        registry.register("a:pan".into(), Arc::new(Nothing));
        registry.register("a:pan".into(), last.clone());
        registry.register("minecraft:shield".into(), Arc::new(Nothing));
        assert_eq!(
            registry.initial_owners().collect::<Vec<_>>(),
            vec![("a:pan", None), ("minecraft:shield", None)]
        );
        let (renderers, replaced) = registry.into_renderers();
        assert_eq!(renderers.len(), 2);
        assert!(Arc::ptr_eq(&renderers["a:pan"], &last));
        assert_eq!(replaced.len(), 1);
        assert_eq!(replaced[0].kind, "a:pan");
    }

    /// A drawer registered over a renderer of its type replaces it, and the other way round.
    #[test]
    fn a_drawer_and_a_renderer_replace_each_other() {
        struct Draws;
        impl SpecialItemDrawer for Draws {
            fn submit(
                &self,
                _: &ItemStack,
                _: ItemDisplayContext,
                _: f32,
                _: f32,
                _: &mut dyn BlockEntityDrawContext,
            ) -> Result<(), String> {
                Ok(())
            }
        }
        let mut registry = SpecialModelRendererRegistry::default();
        registry.register("a:geo".into(), Arc::new(Nothing));
        registry.register_drawer("a:geo".into(), Arc::new(Draws));
        registry.register_drawer("a:other".into(), Arc::new(Draws));
        registry.register("a:other".into(), Arc::new(Nothing));
        registry.register_drawer("a:geo".into(), Arc::new(Draws));
        let (renderers, drawers, replaced) = registry.into_all();
        assert_eq!(renderers.keys().collect::<Vec<_>>(), ["a:other"]);
        assert_eq!(drawers.keys().collect::<Vec<_>>(), ["a:geo"]);
        assert_eq!(replaced.len(), 3);
    }

    /// A part's helpers move and tint it without turning it.
    #[test]
    fn a_part_moves_after_its_transform() {
        let part = SpecialModelPart::new("a:item/b")
            .with_transform([2.0, 0.0, 0.0, 1.0, 0.0, 2.0, 0.0, 0.0, 0.0, 0.0, 2.0, 0.0])
            .translated([0.5, 0.25, 0.0])
            .with_tints(vec![0xFF00_FF00]);
        assert_eq!(
            part.transform,
            [2.0, 0.0, 0.0, 1.5, 0.0, 2.0, 0.0, 0.25, 0.0, 0.0, 2.0, 0.0]
        );
        assert_eq!(part.tints, [0xFF00_FF00]);
    }

    #[test]
    fn layer_owns_item_transform_and_context_defaults_to_stack() {
        assert_eq!(SpecialModelContext::default(), SpecialModelContext::STACK);
        assert_ne!(SpecialModelContext::STACK, SpecialModelContext::FRAME);

        let transform = ItemModelTransform::new([10.0, 20.0, 30.0], [0.1, 0.2, 0.3], [0.5; 3]);
        let layer = ItemModelLayer::new("a:item/blade").with_item_transform(transform);
        assert_eq!(layer.model, "a:item/blade");
        assert_eq!(layer.item_transform, Some(transform));

        let converted = ItemModelLayer::from(SpecialModelPart::new("a:item/hilt"));
        assert_eq!(converted.model, "a:item/hilt");
        assert_eq!(converted.item_transform, None);

        let converted_with_t = ItemModelLayer::from(
            SpecialModelPart::new("a:item/hilt").with_item_transform(transform),
        );
        assert_eq!(converted_with_t.item_transform, Some(transform));

        let mut registry = SpecialModelRendererRegistry::default();
        registry.register("a:static".into(), Arc::new(Nothing));
        registry.register_with_context(
            "a:animated".into(),
            SpecialModelContext::FRAME,
            Arc::new(Nothing),
        );
        let (renderers, _) = registry.into_renderers_with_context();
        assert_eq!(renderers["a:static"].0, SpecialModelContext::STACK);
        assert_eq!(renderers["a:animated"].0, SpecialModelContext::FRAME);
    }
}
