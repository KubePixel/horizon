pub use world::surface_rules::{MaterialConditionType, MaterialContext};
mod __private {
    /// The registered material condition types and the added surface rules, for the executable
    /// to hand to the engine before any world opens.
    pub use crate::world::surface_rules::{
        material_condition_type_declarations, surface_rule_declarations,
    };
}
