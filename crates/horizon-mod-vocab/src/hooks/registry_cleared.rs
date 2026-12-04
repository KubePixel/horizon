//! The `registry_cleared` hook: declarations the mod API generator reads (see `hooks/mod.rs`).

pub trait Hooks {
    /// A registry that had sealed is about to be sealed again, so its entries are dropped
    /// (`IRegistryExtension.addCallback(ClearCallback)`): a resource reload re-reads every
    /// registry. The entries are then told again, then `registry_baked`. Not told at the first
    /// seal. Filter on `registry`: every mod hears every registry.
    #[hook(
        side = "both",
        contract = "listen",
        neoforge = "IRegistryExtension.addCallback",
        cancellable = false
    )]
    fn registry_cleared(registry: &str);
}
