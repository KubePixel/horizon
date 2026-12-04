//! The `registry_baked` hook: declarations the mod API generator reads (see `hooks/mod.rs`).

pub trait Hooks {
    /// A registry has baked: every one of its entries was told through `registry_entry_sealed`
    /// and `count` is how many there were (`IRegistryExtension.addCallback(BakeCallback)`).
    /// Told for every registry the game holds, the vanilla kinds included, with the mods'
    /// entries in them; once per seal, after the registry's last `registry_entry_sealed`. A
    /// registry that is sealed again (a resource reload) is told `registry_cleared` first.
    /// Filter on `registry`: every mod hears every registry.
    #[hook(
        side = "both",
        contract = "listen",
        neoforge = "IRegistryExtension.addCallback",
        cancellable = false
    )]
    fn registry_baked(registry: &str, count: u32);
}
