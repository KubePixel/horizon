//! The `on_damage_taken` hook: declarations the mod API generator reads (see `hooks/mod.rs`).

pub trait Hooks {
    /// NeoForge's `ILivingEntityExtension.onDamageTaken`: the living entity `entity` of type
    /// `kind` has been hurt by the hit `container` describes, with its final values (health
    /// damage, 0 when none was taken). Told at the same moment as `living_damage_post`, once per
    /// hit that passed the incoming-damage event and the invulnerability cooldown, but only to
    /// the `EntityPart`s attached to the entity's type; an entity type with no part costs one
    /// table lookup. It only listens. Server-side.
    #[hook(
        side = "server",
        contract = "listen",
        scope = "entity",
        key = "kind",
        host = "level",
        neoforge = "ILivingEntityExtension.onDamageTaken",
        target = "horizon_client::game::native_hooks::on_damage_taken::HitLevel<'_>::native_on_damage_taken"
    )]
    fn on_damage_taken();
}
