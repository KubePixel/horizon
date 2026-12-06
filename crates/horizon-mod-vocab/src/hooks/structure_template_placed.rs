//! The `structure_template_placed` hook: declarations the mod API generator reads (see `hooks/mod.rs`).

pub trait Hooks {
    /// `StructureTemplate.placeInWorld` has placed `template` (its id; empty for a template
    /// read from elsewhere) at `origin`, turned by `rotation` and `mirror`: `bounds` is the
    /// box the whole template fills. Fires after its blocks, block entities, neighbour updates
    /// and entities were written, and not when `structure_template_placing` cancelled it or
    /// the template had nothing to place. Server-side, on the worldgen worker threads and the
    /// server thread, with the server's worldgen `context`: no `Host`, no writes; a mod that
    /// needs to write registers a structure processor instead.
    #[hook(
        side = "server",
        contract = "listen",
        context = "worldgen",
        target = "mod_api::world::structure_rules::native_structure_template_placed",
        neoforge = "none (a Mixin target in NeoForge: StructureTemplate.placeInWorld)"
    )]
    fn structure_template_placed();
}
