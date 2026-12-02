//! Registry aliases (NeoForge's `IRegistryExtension.addAlias`): an old id that resolves to the
//! entry that replaced it, so saves, stacks and data naming the old id still load. The game
//! installs the mods' aliases once, after checking them; readers here ask by registry and id.
use crate::nbt::Tag;
use std::collections::HashMap;
use std::sync::RwLock;

type Aliases = HashMap<(String, String), String>;
static ALIASES: RwLock<Option<Aliases>> = RwLock::new(None);

/// Replaces the installed aliases: `(registry, old, new)` rows, each `old` kept once.
pub fn install(rows: impl IntoIterator<Item = (String, String, String)>) {
    let map: Aliases = rows.into_iter().map(|(r, old, new)| ((r, old), new)).collect();
    *ALIASES.write().unwrap_or_else(|e| e.into_inner()) = (!map.is_empty()).then_some(map);
}

/// The id `old` of `registry` (`minecraft:block`, `minecraft:item`, ...) was renamed to, followed
/// through chains of aliases.
pub fn resolve(registry: &str, old: &str) -> Option<String> {
    let guard = ALIASES.read().unwrap_or_else(|e| e.into_inner());
    let map = guard.as_ref()?;
    let mut id = old;
    // A chain longer than the table is a loop, which the game refuses at install.
    for _ in 0..=map.len() {
        match map.get(&(registry.to_owned(), id.to_owned())) {
            Some(next) => id = next,
            None => break,
        }
    }
    (id != old).then(|| id.to_owned())
}

/// Rewrites the string at `tag`'s `id` to its alias, if it has one.
pub fn rewrite_id(registry: &str, tag: &mut Tag) {
    let Some(Tag::String(id)) = tag.get_mut("id") else {
        return;
    };
    if let Some(new) = resolve(registry, &id.to_string_lossy()) {
        *id = new.as_str().into();
    }
}
