//! Surface rules a mod registers in code: the condition types a material rule's
//! `if_true` names, and the rules appended to a noise settings' surface rule. Handed over once
//! at startup by
//! [`Registrar::register_material_condition_type`](crate::Registrar::register_material_condition_type)
//! and [`Registrar::add_surface_rule`](crate::Registrar::add_surface_rule).
//!
//! In 26.3 the surface rules are no longer `SurfaceRules`: they are the material rules and
//! conditions of `net.minecraft.world.level.levelgen.material` (`MaterialRuleContext`,
//! `MaterialCondition`, `MaterialRule`). As for [`Feature`](crate::Feature), there is no
//! `Host`: a condition runs on the worldgen worker threads while the surface of a chunk is
//! built, so a type is `Send + Sync`, keeps no mutable state and is deterministic for the seed.
use crate::StructureRandom;
use horizon_core::nbt::Tag;
use std::sync::Arc;

/// What a mod's condition reads while a material rule tests it: vanilla's
/// `MaterialRuleContext`, for the block being decided.
pub trait MaterialContext {
    /// The condition's own JSON object (`type` and its fields) as NBT, converted once at load.
    fn config(&self) -> Arc<Tag>;
    /// `MaterialRuleContext.blockX`, `blockY` and `blockZ`: the block being decided.
    fn block_pos(&self) -> [i32; 3];
    /// `MaterialRuleContext.blockY()`.
    fn block_y(&self) -> i32 {
        self.block_pos()[1]
    }
    /// `MaterialRuleContext.stoneDepthAbove`: how many blocks of stone-like ground lie above
    /// this one in the column.
    fn stone_depth_above(&self) -> i32;
    /// `MaterialRuleContext.stoneDepthBelow`: the same below.
    fn stone_depth_below(&self) -> i32;
    /// `MaterialRuleContext.surfaceDepth`: the column's surface depth noise.
    fn surface_depth(&self) -> i32;
    /// `MaterialRuleContext.waterHeight`: the height of the water above the column, or
    /// `i32::MIN` when it has none.
    fn water_height(&self) -> i32;
    /// `MaterialRuleContext.biome`: the id of the biome at the block, `None` when the surface
    /// cannot read one.
    fn biome(&mut self) -> Option<String>;
    /// `MaterialSystem`'s noise of this name (`minecraft:surface`, `minecraft:calcite`) sampled
    /// at the block's x and z (y 0, the surface noises being two-dimensional). `None` for a
    /// noise the game does not have.
    fn noise(&mut self, name: &str) -> Option<f64>;
    /// A random of `name` positioned at the block (`MaterialSystem.getOrCreateRandom(name)
    /// .at(pos)`): the same world seed, name and block always give the same draws.
    fn positional_random(&mut self, name: &str) -> &mut dyn StructureRandom;
}

/// A mod's material condition: a `MaterialCondition` subclass, whose type a rule's `if_true`
/// names as `{"type": "modid:thing"}`. Implemented once, kept by the game; deterministic and
/// stateless.
pub trait MaterialConditionType: Send + Sync + 'static {
    /// `MaterialCondition.test`: whether the condition holds for the block `context` shows.
    /// The answer is kept for the block, as vanilla keeps a condition's, so it must depend
    /// on the context alone.
    fn matches(&self, context: &mut dyn MaterialContext) -> bool;
}

/// A registered condition type, for the game's startup adapter.
pub(crate) struct MaterialConditionTypeInfo {
    pub(crate) id: Box<str>,
    pub(crate) ty: Arc<dyn MaterialConditionType>,
}

/// A surface rule a mod adds to a noise settings, as the registrar recorded it.
pub(crate) struct SurfaceRuleInfo {
    pub(crate) noise_settings: Box<str>,
    pub(crate) rule: Box<str>,
    pub(crate) priority: i32,
}

/// Registered condition types, for the hidden game integration boundary.
// hidden: the game's startup adapter reads the registered types; mods declare them through the registrar.
#[doc(hidden)]
pub fn material_condition_type_declarations() -> Vec<(String, Arc<dyn MaterialConditionType>)> {
    crate::parts::installed_material_condition_type_list()
        .iter()
        .map(|info| (info.id.to_string(), info.ty.clone()))
        .collect()
}

/// The surface rules the mods added, as `(noise settings id, rule JSON, priority)`, for the
/// hidden game integration boundary.
// hidden: the game's startup adapter reads the added rules; mods declare them through the registrar.
#[doc(hidden)]
pub fn surface_rule_declarations() -> Vec<(String, String, i32)> {
    crate::parts::installed_surface_rule_list()
        .iter()
        .map(|info| {
            (
                info.noise_settings.to_string(),
                info.rule.to_string(),
                info.priority,
            )
        })
        .collect()
}
