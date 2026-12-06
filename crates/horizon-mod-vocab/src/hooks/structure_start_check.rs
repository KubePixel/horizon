//! The `structure_start_check` hook: declarations the mod API generator reads (see `hooks/mod.rs`).

pub trait Hooks {
    /// A structure set has picked `structure` to start in `chunk` and the game is about to
    /// build the start (vanilla's `ChunkGenerator.tryGenerateStructure`, called once per
    /// structure the set tries). Set `cancel` to veto it: the structure counts as one that
    /// could not start there, so a set with several structures goes on to the next by its
    /// weights, as it does after a start that fails its biome check, and a one-structure
    /// set starts nothing. `structure_set` is the set that chose it; `seed` is the
    /// generator's world seed, the only level identity a worker has. Server-side, on the
    /// worldgen worker threads, with the server's worldgen `context`: no `Host`, no writes.
    #[notes = r#"## Vetoing a structure start

- **`structure_start_check(context, event)`**: the place Mixins hook `ChunkGenerator.tryGenerateStructure` for (YUNG's API, Mo' Structures: "no village inside my city"). It fires after the set's placement, frequency, exclusion zone and biome checks passed and before the structure's own generation, so a veto costs nothing but the check itself. `event.structure` and `event.structure_set` are ids (`minecraft:village_plains`, `minecraft:villages`), `event.chunk` the start chunk, `event.seed` the world seed. Set `event.cancel` to refuse.
- **Determinism.** It runs on the worldgen worker threads, and the game may ask again for the same chunk (a locate, a rebuilt start cache), so answer from the arguments alone: the same seed must give the same answer. It is not asked for `/place structure` (no set picks that start) or for starts a chunk saved.
- **Disabling a whole set** needs no listener: `Registrar::disable_structure_set("minecraft:strongholds")` removes it at startup.
- **Cost.** With no listener the generator pays one subscription check per structure a set tries."#]
    #[hook(
        side = "server",
        contract = "cancel",
        out = "cancel",
        context = "worldgen",
        target = "mod_api::world::structure_rules::native_structure_start_check",
        neoforge = "none (a Mixin target in NeoForge: ChunkGenerator.tryGenerateStructure)"
    )]
    fn structure_start_check();
}
