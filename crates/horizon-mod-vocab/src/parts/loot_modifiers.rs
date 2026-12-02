//! Global loot modifier types (NeoForge's `GlobalLootModifierSerializer` codecs): a mod
//! registers a type by id; datapacks list modifier files that name it.
use super::*;
use crate::wire::{Reader, Wire, WireError, Writer};

crate::wire::wire_handlers::handler!(dyn LootModifierHandler, "LootModifierHandler");

/// What a loot modifier is told about the roll: an owned copy of `LootDrops`.
#[derive(Clone, Debug, PartialEq, horizon_mod_api_macros::Wire)]
#[non_exhaustive]
pub struct LootModifierContext {
    /// The loot table rolled (`minecraft:blocks/stone`); empty when none rolled.
    pub table: String,
    /// The level they drop in.
    pub dimension: String,
    /// `LootContextParams.ORIGIN`.
    pub origin: [f64; 3],
    /// The broken block's position.
    pub block_pos: Option<[i32; 3]>,
    /// The broken block's state.
    pub block: Option<crate::BlockState>,
    /// The mob that died or the entity a use dropped from: its type (`minecraft:zombie`).
    pub entity: Option<String>,
    /// The player who broke the block or killed the mob.
    pub player: Option<u128>,
    /// The tool (`LootContextParams.TOOL`).
    pub tool: Option<crate::ItemStack>,
    /// The radius of the explosion that broke the block.
    pub explosion: Option<f32>,
}

impl LootModifierContext {
    /// An owned copy of what `loot_drops` hears.
    pub fn from_drops(drops: &crate::LootDrops<'_>) -> Self {
        Self {
            table: drops.table.into(),
            dimension: drops.dimension.into(),
            origin: drops.origin,
            block_pos: drops.block.map(|(pos, _)| pos),
            block: drops.block.map(|(_, state)| state),
            entity: drops.entity.map(|(_, kind)| kind.into()),
            player: drops.player,
            tool: drops.tool.cloned(),
            explosion: drops.explosion,
        }
    }
}

/// A loot modifier type's behaviour.
pub trait LootModifierHandler: Send + Sync + 'static {
    /// Edit what the table generated: return the stacks to drop (empty ones don't drop).
    /// `fields` is the modifier file's JSON object, `type` and `conditions` included. Only
    /// called when the file's `conditions` hold. An `Err` is logged and leaves the stacks as
    /// they were.
    fn apply(
        &self,
        generated: Vec<crate::ItemStack>,
        context: LootModifierContext,
        fields: &str,
    ) -> Result<Vec<crate::ItemStack>, String>;
}

/// Registrar operations for loot modifier types.
pub trait LootModifiersRegistrar {
    /// Register the loot modifier type `id` (`mymod:add_item`, as a modifier file's `type`).
    /// Datapacks list modifier files in `data/neoforge/loot_modifiers/global_loot_modifiers.json`
    /// (`entries`, applied in order); each is `data/<ns>/loot_modifiers/<path>.json` with `type`,
    /// `conditions` (loot conditions) and the type's own fields. They run after a block's, a
    /// mob's or a use's loot table is rolled, at the `loot_drops` step, before its listeners. A
    /// file naming an unknown type or failing to parse is logged and skipped. An id outside the
    /// mod's namespace or registered twice refuses the mods.
    fn loot_modifier_type(&mut self, id: &str, handler: Arc<dyn LootModifierHandler>);
}

/// The handler of the enabled mod's loot modifier type `id`.
pub fn loot_modifier_handler(id: &str) -> Option<Arc<dyn LootModifierHandler>> {
    let (owner, handler) = installed()?.keys.loot_modifiers.get(id)?;
    crate::mod_index_on(*owner).then(|| handler.clone())
}

/// Whether an enabled mod registered any loot modifier type (so modifier files can matter).
pub fn loot_modifier_types_installed() -> bool {
    installed().is_some_and(|i| !i.keys.loot_modifiers.is_empty())
}
