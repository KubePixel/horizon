//! The `block_pattern_cell` hook: declarations the mod API generator reads (see `hooks/mod.rs`).

pub trait Hooks {
    /// One cell of a vanilla block pattern is being matched (`BlockPattern.matches`, the
    /// `BlockInWorld` predicate of one key). `pattern` names the build: `minecraft:iron_golem`,
    /// `minecraft:snow_golem`, `minecraft:copper_golem` (`CarvedPumpkinBlock`) or
    /// `minecraft:wither` (`WitherSkullBlock`). `base` is the base pattern (`getOrCreate*Base`,
    /// which `canSpawnGolem` and the dispenser's wither skull check ask before the head is
    /// there), otherwise the full one (`trySpawnGolem`, `checkSpawn`, for every way a head is
    /// placed: a player, a dispenser, a command, a mod). `key` is the cell's pattern char ('^'
    /// the head, '#' a body block, '~' an empty cell), `pos` and `state` the block tested there.
    /// `matches` arrives holding vanilla's answer; set it either way (Fabric mods replace
    /// `getOrCreateIronGolemFull`/`Base` to accept replaceable blocks beside the legs). Asked
    /// for every cell tested, in vanilla's search order, until a cell fails. Read-only.
    /// Server-side.
    #[hook(
        side = "server",
        contract = "listen",
        host = "read",
        cancellable = false,
        neoforge = "none (NeoForge has no such event)"
    )]
    fn block_pattern_cell();
}
