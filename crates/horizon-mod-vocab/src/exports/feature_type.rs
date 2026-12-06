pub use world::feature_rules::{EndSpike, Feature, FeaturePlaceContext};
mod __private {
    /// The registered feature types, for the executable to hand to the engine before any
    /// world opens.
    pub use crate::world::feature_rules::feature_type_declarations;
}
