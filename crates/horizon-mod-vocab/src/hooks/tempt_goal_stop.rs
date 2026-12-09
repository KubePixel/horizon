//! The `tempt_goal_stop` hook: declarations the mod API generator reads (see `hooks/mod.rs`).

pub trait Hooks {
    /// A tempt goal of `mob` (a [`MobRef`]) just stopped (vanilla's `TemptGoal.stop`, also its
    /// subclasses: the cat's and ocelot's, `TemptGoal.ForNonPathfinders` of the happy ghast and the
    /// sulfur cube): the player put the food away, moved and scared it, or a higher-priority goal
    /// such as panic or breeding took over. `calm_down` arrives as the calm-down vanilla just set,
    /// `reducedTickDelay(100)` (50): the number of the goal's later `canUse` checks that refuse
    /// before the mob follows food again (about 100 ticks). Write it: 0 lets the mob follow on its
    /// next check, as Fabric's No Animal Tempt Delay does with Mixin; values below 0 count as 0.
    /// Each listener sees what the one before wrote. Told only while a mod listens; it runs inside
    /// the mob's tick, so the game is read-only there and `mob` resolves through the tick's own view
    /// as in `mob_despawn`. Brain-driven tempting (`FollowTemptation`, also the armadillo's and
    /// camel's) has its own cooldown and is not told. Server-side.
    #[hook(
        side = "server",
        contract = "listen",
        host = "read",
        target = "horizon_client::game::native_hooks::tempt_goal_stop::NativeHookHost<'_>::native_tempt_goal_stop",
        cancellable = false,
        neoforge = "none (vanilla TemptGoal.stop; NeoForge adds no event for it)"
    )]
    fn tempt_goal_stop();
}
