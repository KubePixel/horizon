//! The `mob_effect_removed` hook: declarations the mod API generator reads (see `hooks/mod.rs`).

pub trait Hooks {
    /// The resolved `EffectKey` `effect` (amplifier `amplifier`) left the living entity `entity`
    /// (a [`LivingRef`], the player's own included) by a removal: a command or milk, a cure, a
    /// mod's removal helper, once `mob_effect_remove` let it go (Fabric's
    /// `ServerMobEffectEvents.AFTER_REMOVE`; an effect running out is `mob_effect_expired`).
    /// Server-side.
    #[hook(
        side = "server",
        contract = "listen",
        neoforge = "none (MobEffectEvent.Remove is asked before; NeoForge has no after-removal event)",
        fabric = "ServerMobEffectEvents.AFTER_REMOVE"
    )]
    fn mob_effect_removed();
}
