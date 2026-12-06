//! Fluids a mod declares in code (`Registrar::declare_fluid`): in no data export, yet a tag file
//! of the mod's data may list them. The game installs the ids once the mods' fluids resolve;
//! the tag loader counts them among the fluid registry's ids.
use std::collections::HashSet;
use std::sync::RwLock;

static IDS: RwLock<Option<HashSet<String>>> = RwLock::new(None);

/// Replaces the installed ids (`ns:path`, sources and flowing forms).
pub fn install(ids: impl IntoIterator<Item = String>) {
    *IDS.write().unwrap_or_else(|e| e.into_inner()) = Some(ids.into_iter().collect());
}

/// The installed ids.
pub fn all() -> Vec<String> {
    let guard = IDS.read().unwrap_or_else(|e| e.into_inner());
    guard.iter().flatten().cloned().collect()
}
