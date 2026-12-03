//! The `registry_entry_sealed` hook: declarations the mod API generator reads (see `hooks/mod.rs`).

pub trait Hooks {
    /// A registry a mod declared (`declare_mod_registry`) has sealed, and this is one of its
    /// entries (`IRegistryExtension.addCallback`, which NeoForge calls for each entry as the
    /// registry bakes): `registry` is its name, `id` the entry and `index` its slot, the
    /// position it was registered in. Told once for each entry, in registration order (the
    /// order mods ran in, then each mod's own), after every mod's `register` and before any
    /// world or screen opens, on both sides. Filter on `registry`: every mod hears every
    /// registry. A vanilla registry's entries are read with `registry_entries`; mod content
    /// added to it by `register` is not told here.
    #[hook(
        side = "both",
        contract = "listen",
        neoforge = "IRegistryExtension.addCallback",
        cancellable = false
    )]
    fn registry_entry_sealed(registry: &str, id: &str, index: u32);
}
