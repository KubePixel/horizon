//! Beds' `occupied` (`BedBlock.OCCUPIED`): the head of a bed someone sleeps
//! in, which the foot copies (`updateShape`). `LivingEntity.startSleeping`
//! sets it and `stopSleeping` clears it. A villager's come with its mob
//! events (`MobEvent::BedOccupied`); a player's bed is set when it lies
//! down (`try_sleep`) and freed in the level's tick once nobody sleeps in it
//! any more, whichever way they got up: waking, the Leave Bed button, death,
//! a broken bed, or leaving the game.
use super::native_hooks::SleepProblem;
use super::{Dim, Game};
use horizon_client::Result;
use horizon_client::bed_geometry::{SleepOn, pos_to_bed, shape_top, slept_on};
use horizon_core::geometry::{Aabb, Direction, Vec3};
use horizon_world::registry::BlockStateId;
use mod_api::LivingRef;

impl Game<'_> {
    /// `BedRule.canSleep` of the current dimension's bed rule.
    pub(super) fn bed_can_sleep_now(&self) -> bool {
        self.dimension_type()
            .bed_rule
            .can_sleep
            .test(self.dark_outside())
    }
    /// What `CanContinueSleepingEvent.getProblem` holds for a sleeper: its bed gone
    /// (`checkBedExists`), or for a player (`Player.tick`) a bed rule that no longer lets
    /// them sleep.
    pub(super) fn sleep_problem(&self, bed_exists: bool, player: bool) -> Option<SleepProblem> {
        if !bed_exists {
            Some(SleepProblem::NotPossibleHere)
        } else if player && !self.bed_can_sleep_now() {
            Some(SleepProblem::NotPossibleNow)
        } else {
            None
        }
    }
    /// `LivingEntity.checkBedExists` for `sleeper` at `head`: the block there
    /// is a bed, unless a mod's `allow_bed` answers otherwise (a block of its
    /// own taken for a bed, or a bed refused). `None` asks no mod.
    pub(super) fn bed_exists(&self, head: [i32; 3], sleeper: Option<LivingRef>) -> bool {
        let state = self.world.block(head[0], head[1], head[2]);
        let mut is_bed = self.is_bed(state);
        if let Some(sleeper) = sleeper
            && self.native_authoritative()
            && mod_api::__private::listened(mod_api::HookId::AllowBed)
        {
            self.native_allow_bed(sleeper, head, state, &mut is_bed);
        }
        is_bed
    }
    /// `LivingEntity.getBedOrientation` for the player in place lying at
    /// `head`: a bed's `facing`, which a mod's `sleeping_direction` may
    /// change.
    pub(super) fn sleeping_direction(&self, head: [i32; 3]) -> Option<Direction> {
        let state = self.world.block(head[0], head[1], head[2]);
        let facing = self
            .pack
            .assets
            .registry
            .state(state)
            .filter(|_| self.is_bed(state))
            .and_then(|s| s.properties.get("facing"));
        let mut direction = match facing.map(String::as_str) {
            Some("north") => Some(Direction::North),
            Some("south") => Some(Direction::South),
            Some("west") => Some(Direction::West),
            Some("east") => Some(Direction::East),
            _ => None,
        };
        if self.native_authoritative()
            && mod_api::__private::listened(mod_api::HookId::SleepingDirection)
            && let Some(player) = self.effect_living_ref(None)
        {
            self.native_sleeping_direction(player, head, &mut direction);
        }
        direction
    }
    /// `setBlockAndUpdate(head, state.setValue(OCCUPIED, occupied))`, when
    /// the block at `head` is still a bed and not already so. `sleeper` lies
    /// down or got up.
    pub(super) fn set_bed_occupied(
        &mut self,
        head: [i32; 3],
        sleeper: Option<LivingRef>,
        occupied: bool,
    ) {
        // `bed_occupation`: a mod's own bed block marks itself.
        if mod_api::__private::listened(mod_api::HookId::BedOccupation) {
            let (dimension, mut handled) = (self.dim.id().to_owned(), false);
            self.native_bed_occupation(&dimension, head, sleeper, occupied, &mut handled);
            if handled {
                return;
            }
        }
        let registry = &self.pack.assets.registry;
        let Some(mut state) = registry
            .state(self.world.block(head[0], head[1], head[2]))
            .cloned()
        else {
            return;
        };
        let value = if occupied { "true" } else { "false" };
        if state.properties.get("occupied").is_none_or(|v| v == value) {
            return;
        }
        state.properties.insert("occupied".into(), value.into());
        let Some(id) = registry.id(&state) else {
            return;
        };
        if let Err(e) = self.level_set(head, id) {
            log::warn!("could not mark the bed at {head:?} occupied={value}: {e}");
        }
    }

    /// `LivingEntity.startSleeping` for the player in place (the host, or
    /// a guest during its turn): the bed it lies in is occupied.
    pub(super) fn occupy_bed(&mut self, head: [i32; 3]) {
        let sleeper = self.own_entity_id();
        self.set_bed_occupied(head, self.effect_living_ref(Some(sleeper)), true);
        if !self
            .player_beds
            .iter()
            .any(|b| (b.0, b.1) == (self.dim, head))
        {
            self.player_beds.push((self.dim, head, sleeper));
        }
    }

    /// Whether a player in the level in place still sleeps in `head`.
    fn player_in_bed(&self, head: [i32; 3]) -> bool {
        self.sleeping == Some(head)
            || self.lan.as_ref().is_some_and(|h| {
                h.hub
                    .guests
                    .iter()
                    .any(|g| g.bed == Some(head) && g.dimension == self.dim.id())
            })
    }

    /// `LivingEntity.stopSleeping` for the players who got up: the beds of
    /// this level nobody sleeps in any more are free again. Runs in each
    /// level's tick, after the players' packets and sleep ticks, never inside
    /// a guest's turn.
    pub(super) fn free_left_beds(&mut self) {
        let dim = self.dim;
        let left: Vec<([i32; 3], i32)> = self
            .player_beds
            .iter()
            .filter(|(d, head, _)| *d == dim && !self.player_in_bed(*head))
            .map(|(_, head, sleeper)| (*head, *sleeper))
            .collect();
        for (head, sleeper) in left {
            self.player_beds.retain(|b| (b.0, b.1) != (dim, head));
            self.set_bed_occupied(head, self.effect_living_ref(Some(sleeper)), false);
            // AbstractBedBlock.onStopSleeping: the Overworld's straw_bed_rule
            // has destroy_on_leave, so a straw bed breaks when its sleeper gets up.
            let bed = self.world.block(head[0], head[1], head[2]);
            let straw = &*self.res.facts().get(bed).name == "minecraft:straw_bed";
            if straw
                && self.dimension_type_of(dim).straw_bed_rule.destroy_on_leave
                && let Err(e) = self.destroy_straw_bed(head)
            {
                log::warn!("could not break the straw bed at {head:?}: {e}");
            }
        }
    }

    /// The levels with a bed a player marked occupied: they tick until the
    /// bed is freed.
    pub(super) fn player_bed_levels(&self) -> impl Iterator<Item = Dim> + '_ {
        self.player_beds.iter().map(|(d, _, _)| *d)
    }

    /// `PlayerList.removeAll` before the server's last save: every player
    /// leaves (`ServerPlayer.disconnect` stops its sleep), so no bed is
    /// saved occupied by a player who is not in it when the world opens
    /// again. Each bed is freed in its own level.
    pub(super) fn free_player_beds(&mut self) -> Result<()> {
        if self.player_beds.is_empty() {
            return Ok(());
        }
        let back = self.dim;
        for (dim, head, sleeper) in std::mem::take(&mut self.player_beds) {
            self.enter_level(dim)?;
            // A client holds no other levels (`enter_level`).
            if self.dim == dim {
                self.set_bed_occupied(head, self.effect_living_ref(Some(sleeper)), false);
            }
        }
        self.enter_level(back)
    }
}

impl Game<'_> {
    /// The bed's `part`: head or foot.
    fn bed_part(&self, state: BlockStateId) -> Option<&str> {
        self.pack
            .assets
            .registry
            .state(state)
            .and_then(|s| s.properties.get("part"))
            .map(String::as_str)
    }
    /// `LivingEntity.startSleeping`'s height: the top of the shape the player
    /// lies on, measured from the head's own y - a straw bed's head from its
    /// foot's - or `None` when there is no such shape, in which case the
    /// player does not lie down at all. The block must be a bed for `sleeper`
    /// (`bed_exists`).
    pub(super) fn sleep_height(&self, head: [i32; 3], sleeper: Option<LivingRef>) -> Option<f64> {
        if !self.bed_exists(head, sleeper) {
            return None;
        }
        let state = self.world.block(head[0], head[1], head[2]);
        let name = &self.res.facts().get(state).name;
        let part = self.bed_part(state);
        let step = self.bed_forward(state);
        let foot_at = [head[0] - step[0], head[1], head[2] - step[2]];
        let foot_state = self.world.block(foot_at[0], foot_at[1], foot_at[2]);
        let foot_name = &self.res.facts().get(foot_state).name;
        let foot_part = self.bed_part(foot_state);
        let on = slept_on(name, part, Some((foot_name, foot_part)))?;
        let at = match on {
            SleepOn::Head => head,
            SleepOn::Foot => foot_at,
        };
        shape_top(
            self.outline_boxes_iter(
                self.world.block(at[0], at[1], at[2]),
                &self.be_anims,
                at,
                true,
            ),
            f64::from(at[1]),
        )
    }
    /// Where the sleeper lies (`setPosToBed`), when the bed gives it a shape.
    pub(super) fn sleeping_position(
        &self,
        head: [i32; 3],
        sleeper: Option<LivingRef>,
    ) -> Option<Vec3> {
        self.sleep_height(head, sleeper)
            .map(|height| pos_to_bed(head, height))
    }
}

/// Whether a monster whose bounding box is `bounds` is in the box
/// `ServerPlayer.startSleepInBed` searches: 8 blocks sideways and 5 up and
/// down from the bottom centre of the bed's head (`Vec3.atBottomCenterOf`),
/// wherever the player stands. `getEntitiesOfClass` takes an entity whose box
/// intersects it (`EntitySection.getEntities`, `AABB.intersects`).
pub(super) fn near_bed(head: [i32; 3], bounds: Aabb) -> bool {
    let (x, y, z) = (
        f64::from(head[0]) + 0.5,
        f64::from(head[1]),
        f64::from(head[2]) + 0.5,
    );
    Aabb::new(
        Vec3::new(x - 8.0, y - 5.0, z - 8.0),
        Vec3::new(x + 8.0, y + 5.0, z + 8.0),
    )
    .intersects(bounds)
}

#[cfg(test)]
mod tests {
    use super::near_bed;
    use horizon_core::geometry::{Aabb, Vec3};

    /// A half-block-wide, 2-tall box from `(x, y, z)` up.
    fn body(x: f64, y: f64, z: f64) -> Aabb {
        Aabb::new(Vec3::new(x, y, z), Vec3::new(x + 0.5, y + 2.0, z + 0.5))
    }

    #[test]
    fn monsters_count_by_box_around_the_bed_head() {
        // The search box: x 2.5..18.5, y 59..69, z -27.5..-11.5.
        let head = [10, 64, -20];
        // Centred 8 east of the head's centre, its box reaches 7.75: caught.
        assert!(near_bed(head, body(18.25, 64.0, -19.75)));
        // A box that only touches a face is outside (the test is strict).
        assert!(!near_bed(head, body(18.5, 64.0, -19.75)));
        assert!(near_bed(head, body(2.25, 64.0, -19.75)));
        assert!(!near_bed(head, body(2.0, 64.0, -19.75)));
        // Feet 6.75 below the head, the box's top 4.75: caught.
        assert!(near_bed(head, body(10.25, 57.25, -19.75)));
        assert!(!near_bed(head, body(10.25, 57.0, -19.75)));
        assert!(near_bed(head, body(10.25, 68.75, -19.75)));
        assert!(!near_bed(head, body(10.25, 69.0, -19.75)));
        assert!(near_bed(head, body(10.25, 64.0, -11.75)));
        assert!(!near_bed(head, body(10.25, 64.0, -11.5)));
    }
}
