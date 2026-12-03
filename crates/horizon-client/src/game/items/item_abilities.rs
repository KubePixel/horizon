//! Item abilities (`ItemAbility`): what a stack can do, asked where vanilla checks the item
//! kind for an action. Vanilla's answer comes first, then the parts of the stack's item
//! (`ItemPart::can_perform_action`, NeoForge's `IItemExtension.canPerformAction`).
use super::Game;
use horizon_client::items::{ItemInfo, ItemStack};

/// The abilities the game asks, plain case-sensitive names, like a mod's own.
pub(in crate::game) mod ability {
    /// A raised item blocks attacks (`blocks_attacks`).
    pub const SHIELD_BLOCK: &str = "shield_block";
    /// Lighting a fire, a campfire, TNT or a dispenser's flint and steel.
    pub const FIRESTARTER_LIGHT: &str = "firestarter_light";
    /// Casting a fishing rod.
    pub const FISHING_ROD_CAST: &str = "fishing_rod_cast";
    /// Throwing a trident (riptide is the same ability).
    pub const TRIDENT_THROW: &str = "trident_throw";
    /// Brushing a suspicious block.
    pub const BRUSH_BRUSH: &str = "brush_brush";
    /// Scoping through a spyglass.
    pub const SPYGLASS_SCOPE: &str = "spyglass_scope";
    /// A sweep attack.
    pub const SWORD_SWEEP: &str = "sword_sweep";
    /// Shearing a mob, a bee nest's honeycombs, a dispenser's shears.
    pub const SHEARS_HARVEST: &str = "shears_harvest";
    /// Carving a pumpkin.
    pub const SHEARS_CARVE: &str = "shears_carve";
    /// Mining a block with shears (the wear shears take).
    pub const SHEARS_DIG: &str = "shears_dig";
    /// Disarming a tripwire by breaking it.
    pub const SHEARS_DISARM: &str = "shears_disarm";
    /// Taking a tamed wolf's armor off.
    pub const SHEARS_REMOVE_ARMOR: &str = "shears_remove_armor";
    /// Cropping a growing plant's head.
    pub const SHEARS_TRIM: &str = "shears_trim";
}

impl Game<'_> {
    /// `ItemStack.canPerformAction(ability)`, once vanilla answered `vanilla`. A stack whose
    /// item has no part for it keeps `vanilla` at the cost of one table lookup, and the stack
    /// is not looked at.
    pub(in crate::game) fn stack_can_perform(
        &self,
        stack: &ItemStack,
        ability: &str,
        vanilla: bool,
    ) -> bool {
        let mut can_perform = vanilla;
        if mod_api::__private::item_listens(mod_api::HookId::CanPerformAction, &stack.item) {
            self.native_can_perform_action(stack, ability, &mut can_perform);
        }
        can_perform
    }

    /// Whether `stack` shears as shears do (`ability`), vanilla's answer being that the item
    /// is the shears.
    pub(in crate::game) fn stack_shears(&self, stack: &ItemStack, ability: &str) -> bool {
        self.stack_can_perform(stack, ability, &*stack.item == "minecraft:shears")
    }

    /// Whether `stack` brushes suspicious blocks (`brush_brush`): the brush, or what its item
    /// parts let.
    pub(in crate::game) fn stack_brushes(&self, stack: &ItemStack) -> bool {
        self.stack_can_perform(stack, ability::BRUSH_BRUSH, &*stack.item == "minecraft:brush")
    }

    /// Whether `stack` scopes (`spyglass_scope`): the spyglass, or what its item parts let.
    pub(in crate::game) fn stack_scopes(&self, stack: &ItemStack) -> bool {
        self.stack_can_perform(
            stack,
            ability::SPYGLASS_SCOPE,
            &*stack.item == "minecraft:spyglass",
        )
    }

    /// Whether the held stack shears a mob (`shears_harvest`): shears, or a stack whose
    /// item parts let it.
    pub(in crate::game) fn held_shears(&self) -> bool {
        self.held()
            .is_some_and(|stack| self.stack_shears(stack, ability::SHEARS_HARVEST))
    }

    /// Whether `stack` carries the `blocks_attacks` component (its own, or its item's unless
    /// removed) as `getUseDuration` and the use animation read it, once the stack's item parts
    /// answered `shield_block`.
    pub(in crate::game) fn stack_carries_blocks_attacks(
        &self,
        stack: &ItemStack,
        info: Option<&ItemInfo>,
    ) -> bool {
        self.stack_can_perform(
            stack,
            ability::SHIELD_BLOCK,
            stack.carries_component(info, "minecraft:blocks_attacks"),
        )
    }
}
