//! The `send_pairing_data` hook: declarations the mod API generator reads (see `hooks/mod.rs`).

pub trait Hooks {
    /// NeoForge's `IEntityExtension.sendPairingData`: `player` (`name`) started tracking the
    /// entity `entity` (its ID, `uuid` its UUID) of type `kind`. Send it what its client needs
    /// to show it with `PlayerRef::send_payload`. Only the `EntityPart`s attached to the entity's
    /// type are asked, with `player_start_tracking`, after the spawn packets rather than bundled
    /// with them; an entity type with no part costs one table lookup. Server-side.
    #[hook(
        side = "server",
        contract = "listen",
        scope = "entity",
        key = "kind",
        neoforge = "IEntityExtension.sendPairingData"
    )]
    fn send_pairing_data();
}
