//! The `extra_worn_stacks` hook: declarations the mod API generator reads (see `hooks/mod.rs`).

pub trait Hooks {
    /// Stacks `entity` wears outside the vanilla equipment slots (an accessory mod's rings,
    /// charms or masks). Push each worn stack to `stacks`; the engine then counts it, after the
    /// armour slots, wherever it asks what a player wears: gold armour for piglins
    /// (`PiglinAi.isWearingSafeArmor`, so `makes_piglins_neutral` runs on it too), boots for
    /// powder snow (`PowderSnowBlock.canEntityWalkOnPowderSnow`, so `can_walk_on_powdered_snow`
    /// runs on it), freeze immunity (`LivingEntity.canFreeze`, `#freeze_immune_wearables`) and a
    /// mask hiding the wearer from an enderman's or creaking's stare (`#gaze_disguise_equipment`).
    /// An extra stack lets the wearer walk on powder snow when it is leather boots, as the feet
    /// slot does, or its item's `can_walk_on_powdered_snow` part says so. Players only. Asked at
    /// most once per entity and tick on each side (the engine keeps the answer for the tick), and
    /// not at all while no mod listens, so a vanilla game pays one flag test; the answer must be a
    /// pure function of
    /// the entity's own state. An empty stack is ignored. Read-only `Host`.
    #[hook(
        side = "both",
        contract = "collect",
        out = "stacks",
        host = "read",
        neoforge = "none (Curios' MixinPiglinAi, MixinPowderSnowBlock and MixinLivingEntity)"
    )]
    fn extra_worn_stacks();
}
