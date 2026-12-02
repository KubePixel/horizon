//! A mod's typed handle on a registry it declares in code: the game keeps names and slots
//! (`Registrar::declare_mod_registry`), this keeps the values, in the declaring mod's memory,
//! which its dependents share (`docs/design/mod-api/mod-extensions.md` section 4).
use std::collections::BTreeMap;
use std::sync::{Mutex, PoisonError};

/// A registry a library mod declares and other mods add entries to, with each entry's value:
///
/// ```rust,ignore
/// pub static CHEMICALS: ModRegistry<Chemical> = ModRegistry::new("chemlib:chemical");
/// // chemlib's register:  CHEMICALS.declare(r)?;
/// // an addon's register: let plasma = CHEMICALS.register(r, "addon:plasma", Chemical::gas(0xff00ff))?;
/// // later:               CHEMICALS.get(plasma), CHEMICALS.slot("addon:plasma"), CHEMICALS.entries()
/// ```
pub struct ModRegistry<T> {
    name: &'static str,
    values: Mutex<BTreeMap<u32, (String, T)>>,
}

impl<T> ModRegistry<T> {
    /// The registry `name` (`<namespace>:<path>` in the declaring mod's namespace).
    pub const fn new(name: &'static str) -> Self {
        Self {
            name,
            values: Mutex::new(BTreeMap::new()),
        }
    }
    /// Its name.
    pub fn name(&self) -> &'static str {
        self.name
    }
    /// Declare it, from the declaring mod's `Hooks::register`.
    pub fn declare(&self, r: &mut dyn crate::Registrar) -> Result<(), String> {
        r.declare_mod_registry(self.name)
    }
    /// Register entry `id` (`<namespace>:<path>`, in a namespace the calling mod owns) with
    /// `value`, from a mod's `Hooks::register`, and answer its slot.
    pub fn register(
        &self,
        r: &mut dyn crate::Registrar,
        id: &str,
        value: T,
    ) -> Result<u32, String> {
        if !id.contains(':') {
            return Err(format!(
                "mod registry {} entry {id:?}: name it <namespace>:<path>",
                self.name
            ));
        }
        let slot = r.register_mod_registry_entry(self.name, id)?;
        self.lock().insert(slot, (id.to_owned(), value));
        Ok(slot)
    }
    /// The slot of entry `id`, if it was registered.
    pub fn slot(&self, id: &str) -> Option<u32> {
        self.lock()
            .iter()
            .find(|(_, (name, _))| name == id)
            .map(|(slot, _)| *slot)
    }
    /// Every entry's slot and name, by slot.
    pub fn entries(&self) -> Vec<(u32, String)> {
        self.lock()
            .iter()
            .map(|(slot, (name, _))| (*slot, name.clone()))
            .collect()
    }
    /// Calls `f` with the value of the entry at `slot`, if there is one.
    pub fn with<R>(&self, slot: u32, f: impl FnOnce(&T) -> R) -> Option<R> {
        self.lock().get(&slot).map(|(_, value)| f(value))
    }
    fn lock(&self) -> std::sync::MutexGuard<'_, BTreeMap<u32, (String, T)>> {
        self.values.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

impl<T: Clone> ModRegistry<T> {
    /// The value of the entry at `slot`, if there is one.
    pub fn get(&self, slot: u32) -> Option<T> {
        self.with(slot, T::clone)
    }
}
