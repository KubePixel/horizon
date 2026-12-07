//! The `advancement_load` hook: declarations the mod API generator reads (see `hooks/mod.rs`).

pub trait Hooks {
    /// The advancement `id` (`minecraft:story/mine_stone`) as it loads, its
    /// JSON after the data packs' and the load conditions, before it is
    /// parsed (Fabric's `AdvancementEvents.MODIFY`). Change its criteria,
    /// rewards, display or parent, or replace it; an advancement the game
    /// cannot parse afterwards is left out. Called once per advancement in id
    /// order whenever the advancement tree loads (a world's open, `/reload`).
    /// It runs with no host. Server-side.
    #[hook(
        side = "server",
        contract = "listen",
        cancellable = false,
        target = "horizon_client_lib::advancements::native_advancement_load",
        fabric = ["AdvancementEvents.REPLACE", "AdvancementEvents.MODIFY"],
    )]
    fn advancement_load();
}
