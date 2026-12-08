//! The `living_hurt_client` hook: declarations the mod API generator reads (see `hooks/mod.rs`).

pub trait Hooks {
    /// The client played the hurt animation of entity `entity` of type `kind` (`minecraft:player`
    /// for the window's own player) from the server's damage event packet
    /// (`ClientPacketListener.handleDamageEvent`, which runs `LivingEntity.handleDamageEvent`):
    /// after the hurt flash restarted and, for the own player, its hurt sound played.
    /// `damage_type` is the damage type's id (`minecraft:fall`) when the client's registry names
    /// it. Neither NeoForge nor Fabric has a client event here; Fabric mods (Controlify,
    /// FancyMenu) mixin into `LivingEntity.handleDamageEvent`. The server's damage is
    /// `living_damage_post`. Client-side.
    #[hook(
        side = "client",
        contract = "listen",
        neoforge = "none (vanilla LivingEntity.handleDamageEvent)",
        cancellable = false
    )]
    fn living_hurt_client();
}
