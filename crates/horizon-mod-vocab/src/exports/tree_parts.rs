pub use world::tree_rules::{
    BlockStateProviderType, FoliageAttachment, FoliagePlacerType, StateProviderContext,
    TreeContext, TrunkPlacerType,
};
mod __private {
    /// The registered tree part types, for the executable to hand to the engine before any
    /// world opens.
    pub use crate::world::tree_rules::{
        foliage_placer_type_declarations, state_provider_type_declarations,
        trunk_placer_type_declarations,
    };
}
