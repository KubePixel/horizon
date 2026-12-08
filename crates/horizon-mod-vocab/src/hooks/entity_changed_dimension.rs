//! The `entity_changed_dimension` hook: declarations the mod API generator reads (see `hooks/mod.rs`).

pub trait Hooks {
    /// `entity`, which is not a player, has arrived in another level (Fabric's
    /// `ServerEntityLevelChangeEvents.AFTER_ENTITY_CHANGE_LEVEL`): `from` is the
    /// level it left and `to` the level it is in now, as dimension ids
    /// (`minecraft:overworld`, `minecraft:the_nether`, `minecraft:the_end`).
    /// Heard once per entity and move, after `entity_join_level` told its
    /// arrival; `entity` names it in `to`, the level in place. Heard for what
    /// a Nether or End portal or a command's teleport (`/execute in ... run
    /// tp`) carries across: items, mobs, boats, minecarts, arrows and other
    /// projectiles, experience orbs, primed TNT, tridents, fireworks and
    /// falling blocks, each passenger of a vehicle too, and the vehicle a
    /// server player rides through a portal with its other riders. Not
    /// heard: a travel `entity_travel_to_dimension` canceled, an End gateway
    /// (its traveller stays in its level), or a player
    /// (`player_changed_dimension`). Server-side.
    #[hook(
        side = "server",
        contract = "listen",
        neoforge = "none (NeoForge has no such event)",
        fabric = "ServerEntityLevelChangeEvents.AFTER_ENTITY_CHANGE_LEVEL"
    )]
    fn entity_changed_dimension();
}
