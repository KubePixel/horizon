//! A player's use click on a moving structure's block (`structure_block_use`): the server casts
//! the player's own view ray against the level's moving structures before the click reaches the
//! world, so a carried block in front of a world block takes it.
use super::Game;

/// `Entity.calculateViewVector`: the unit direction of a look at `yaw` and `pitch`, in degrees.
fn view_vector(yaw: f32, pitch: f32) -> [f64; 3] {
    let (yaw, pitch) = (f64::from(yaw).to_radians(), f64::from(pitch).to_radians());
    [
        -yaw.sin() * pitch.cos(),
        -pitch.sin(),
        yaw.cos() * pitch.cos(),
    ]
}

impl Game<'_> {
    /// The carried block guest `gi` aims at: its view ray within its block reach meets a
    /// block of the level in place's moving structures nearer than `world_point`, the world
    /// block it aimed at (none: the ray's own world hit, if any), looking at `look` (yaw and
    /// pitch; none: where it last looked). With the player's UUID.
    // shortcut: the reach is 4.5, or 5 in creative, without the attribute's modifiers.
    pub(in crate::game) fn guest_structure_aim(
        &self,
        gi: usize,
        world_point: Option<[f64; 3]>,
        look: Option<(f32, f32)>,
    ) -> Option<(u128, mod_api::StructureHit)> {
        if self.live_structures.is_empty() {
            return None;
        }
        let host = self.lan.as_ref()?;
        let g = &host.hub.guests[gi];
        if !host.hub.here(g) || g.spectator() {
            return None;
        }
        let (yaw, pitch) = look.unwrap_or((g.yaw, g.pitch));
        let (eye, look, player) = (g.eye(), view_vector(yaw, pitch), g.uuid);
        let reach = if g.creative() { 5.0 } else { 4.5 };
        let level = self.level(self.dim.id())?;
        let end = [0, 1, 2].map(|k| eye[k] + look[k] * reach);
        let hit = self.level_clip_structures(level, eye, end)?;
        let world_point = world_point.or_else(|| {
            let block = self.level_clip(
                level,
                eye,
                end,
                mod_api::ClipBlock::Outline,
                mod_api::ClipFluid::None,
            )?;
            (!block.miss).then_some(block.location)
        });
        let distance = |p: [f64; 3]| (0..3).map(|k| (p[k] - eye[k]).powi(2)).sum::<f64>();
        if world_point.is_some_and(|p| distance(p) < distance(hit.location)) {
            return None;
        }
        Some((player, hit))
    }

    /// Whether guest `gi`'s use click goes to a moving structure ([`Self::guest_structure_aim`]
    /// against `world_point`, the block it clicked, looking at `look`): if so
    /// `structure_block_use` hears it and the click is spent.
    pub(in crate::game) fn guest_structure_use(
        &mut self,
        gi: usize,
        world_point: Option<[f64; 3]>,
        look: Option<(f32, f32)>,
        offhand: bool,
    ) -> bool {
        let Some((player, hit)) = self.guest_structure_aim(gi, world_point, look) else {
            return false;
        };
        let hand = if offhand { "offhand" } else { "mainhand" };
        self.native_structure_block_use(
            player,
            hit.structure,
            hit.local,
            hit.face,
            hit.location,
            hand,
        );
        true
    }

    /// Guest `gi`'s swing: when it aims at a carried block, `structure_block_attack` hears it.
    pub(in crate::game) fn guest_structure_attack(&mut self, gi: usize) {
        if let Some((player, hit)) = self.guest_structure_aim(gi, None, None) {
            self.native_structure_block_attack(
                player,
                hit.structure,
                hit.local,
                hit.face,
                hit.location,
            );
        }
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_view_vector_points_where_the_player_looks() {
        let close = |a: [f64; 3], b: [f64; 3]| (0..3).all(|k| (a[k] - b[k]).abs() < 1e-6);
        assert!(
            close(super::view_vector(0.0, 0.0), [0.0, 0.0, 1.0]),
            "south"
        );
        assert!(
            close(super::view_vector(90.0, 0.0), [-1.0, 0.0, 0.0]),
            "west"
        );
        assert!(
            close(super::view_vector(0.0, 90.0), [0.0, -1.0, 0.0]),
            "down"
        );
    }
}
