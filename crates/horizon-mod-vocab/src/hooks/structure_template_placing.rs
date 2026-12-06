//! The `structure_template_placing` hook: declarations the mod API generator reads (see `hooks/mod.rs`).

pub trait Hooks {
    /// `StructureTemplate.placeInWorld` is about to place `template` (its id; empty for a
    /// template read from elsewhere) at `origin`, turned by `rotation` and `mirror`:
    /// `bounds` is the box the whole template fills once placed. Set `cancel` to stop the
    /// placement before any block is processed or written. Fires for every template
    /// placement: world generation's structures (jigsaw pieces, legacy pieces, features),
    /// `/place template` and bonemeal. Server-side, on the worldgen worker threads and the
    /// server thread, with the server's worldgen `context`: no `Host`, no writes.
    #[hook(
        side = "server",
        contract = "cancel",
        out = "cancel",
        context = "worldgen",
        target = "mod_api::world::structure_rules::native_structure_template_placing",
        neoforge = "none (a Mixin target in NeoForge: StructureTemplate.placeInWorld)"
    )]
    fn structure_template_placing();
}
