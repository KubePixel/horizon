use super::*;

impl NativeHookHost<'_> {
    /// A tempt goal of `mob` just stopped (`TemptGoal.stop`); `calm_down` arrives as vanilla's
    /// `reducedTickDelay(100)` and a mod may write it. Fired inside the mob's tick. Server-side.
    pub(in crate::game) fn native_tempt_goal_stop(&self, mob: MobRef, calm_down: &mut i32) {
        self.fire_tempt_goal_stop(mob, calm_down);
    }
}
