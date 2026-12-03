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

/// Whether any alias is installed: the data loaders skip their rewrite when none is.
pub fn any() -> bool {
    ALIASES.read().unwrap_or_else(|e| e.into_inner()).is_some()
}

/// A number that changes when the installed aliases do, for caches of loaded data.
pub fn fingerprint() -> u64 {
    use std::hash::{DefaultHasher, Hash, Hasher};
    let guard = ALIASES.read().unwrap_or_else(|e| e.into_inner());
    let mut rows: Vec<_> = guard.iter().flatten().collect();
    rows.sort();
    let mut hasher = DefaultHasher::new();
    rows.hash(&mut hasher);
    hasher.finish()
}

/// The id `id` (qualified or not, not a `#tag`) names in `registries`, followed through aliases.
pub fn resolve_in(registries: &[&str], id: &str) -> Option<String> {
    let qualified;
    let id = if id.contains(':') {
        id
    } else {
        qualified = format!("minecraft:{id}");
        &qualified
    };
    registries.iter().find_map(|registry| resolve(registry, id))
}

/// Rewrites every string in a data file (a recipe, loot table or advancement) that names a
/// retired id of one of `registries` to its replacement. A `type` key's value is never touched.
pub fn rewrite_json(value: &mut serde_json::Value, registries: &[&str]) {
    if !any() {
        return;
    }
    fn walk(value: &mut serde_json::Value, registries: &[&str]) {
        match value {
            serde_json::Value::String(s) if !s.starts_with('#') => {
                if let Some(new) = resolve_in(registries, s) {
                    *s = new;
                }
            }
            serde_json::Value::Array(items) => items.iter_mut().for_each(|v| walk(v, registries)),
            serde_json::Value::Object(map) => map
                .iter_mut()
                .filter(|(key, _)| key.as_str() != "type")
                .for_each(|(_, v)| walk(v, registries)),
            _ => {}
        }
    }
    walk(value, registries);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn json_strings_naming_a_retired_id_resolve_and_types_do_not() {
        install([("minecraft:item".into(), "m:old".into(), "m:new".into())]);
        let mut v = serde_json::json!({
            "type": "m:old",
            "ingredient": ["m:old", "#m:old", "m:other"],
            "result": {"id": "m:old", "count": 1}
        });
        rewrite_json(&mut v, &["minecraft:item"]);
        assert_eq!(
            v,
            serde_json::json!({
                "type": "m:old",
                "ingredient": ["m:new", "#m:old", "m:other"],
                "result": {"id": "m:new", "count": 1}
            })
        );
        install([]);
        assert!(!any());
    }
}
