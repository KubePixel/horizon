//! Exports of the code-declared mod registries.
pub use content::mod_registry::ModRegistry;
pub use parts::{ModRegistryTable, RegistryAlias};
mod __private {
    pub use crate::parts::{mod_registries, mod_registry, registry_aliases};
}
