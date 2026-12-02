//! Registries mods declare in code (`docs/design/mod-api/mod-extensions.md` section 4, NeoForge's
//! `NewRegistryEvent`): the game keeps each registry's name, owner and entries by name and slot;
//! the values stay in the mods ([`crate::ModRegistry`]).
use super::*;

/// A registry a mod declared, with the entries mods registered in it in registration order: an
/// entry's slot is its index, fixed when registration seals and local to the session (saves name
/// entries, never slots).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ModRegistryTable {
    /// `<namespace>:<path>`, in a namespace the declaring mod owns.
    pub name: String,
    /// The declaring mod.
    pub owner: &'static str,
    /// Each entry's registering mod and name (`<namespace>:<path>`).
    pub entries: Vec<(&'static str, String)>,
}

impl ModRegistryTable {
    /// The slot of entry `id`, if registered.
    pub fn slot(&self, id: &str) -> Option<u32> {
        self.entries
            .iter()
            .position(|(_, entry)| entry == id)
            .map(|slot| slot as u32)
    }
}

/// Every registry mods declared, in declaration order.
pub fn mod_registries() -> &'static [ModRegistryTable] {
    installed().map_or(&[], |installed| &installed.keys.mod_registries)
}

/// The mod registry `name`, if a mod declared it.
pub fn mod_registry(name: &str) -> Option<&'static ModRegistryTable> {
    mod_registries().iter().find(|table| table.name == name)
}

/// Registrar operations for registries mods declare in code.
pub trait ModRegistriesRegistrar {
    /// Declare registry `name` (`<namespace>:<path>`, or a bare path in the calling mod's
    /// namespace), owned by the calling mod, from `Hooks::register` (NeoForge's
    /// `NewRegistryEvent`). Its name is in a namespace the mod owns, not `minecraft`, and
    /// declared once; otherwise it comes back as the error and refuses the mods at startup.
    /// Prefer [`crate::ModRegistry::declare`], which keeps the values too.
    fn declare_mod_registry(&mut self, name: &str) -> Result<(), String>;
    /// Register entry `id` in mod registry `registry` and answer its slot, from the calling mod's
    /// `Hooks::register` (NeoForge's `DeferredRegister` / `RegisterEvent` for a mod's registry).
    /// The registry must be declared already (dependency order runs the declaring mod first);
    /// `id` is in a namespace the calling mod owns and unique in the registry; otherwise it comes
    /// back as the error and refuses the mods at startup. Prefer [`crate::ModRegistry::register`].
    fn register_mod_registry_entry(&mut self, registry: &str, id: &str) -> Result<u32, String>;
}
