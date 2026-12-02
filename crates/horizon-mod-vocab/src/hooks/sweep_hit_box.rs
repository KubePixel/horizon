//! The `sweep_hit_box` hook: declarations the mod API generator reads (see `hooks/mod.rs`).

pub trait Hooks {
    /// NeoForge's `IItemExtension.getSweepHitBox`: the box a sweep of weapon `stack` hits around
    /// the target it struck (`Player.doSweepAttack`). `target_min` and `target_max` are the
    /// struck target's box; `hit_min` and `hit_max` arrive with vanilla's answer, that box grown
    /// by 1 block across and 0.25 up and down, and may be set to any box. Entities in it within
    /// 3 blocks of the attacker take the sweep's damage, as in vanilla. Asked on the game that runs
    /// the attack, only of the `ItemPart`s attached to `stack`'s item, once a sweep: whether a
    /// sweep happens at all is `sweep_attack`'s.
    #[hook(
        side = "both",
        contract = "listen",
        scope = "item",
        key = "stack",
        host = "read",
        neoforge = "IItemExtension.getSweepHitBox"
    )]
    fn sweep_hit_box();
}
