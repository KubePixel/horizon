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
    /// Whether guest `gi`'s use click goes to a moving structure: its view ray within its block
    /// reach meets a carried block nearer than `world_point`, the world block it aimed at (none
    /// for a click in the air). If so the hook hears it and the click is spent.
    // shortcut: the reach is 4.5, or 5 in creative, without the attribute's modifiers.
    pub(in crate::game) fn guest_structure_use(
        &mut self,
        gi: usize,
        world_point: Option<[f64; 3]>,
        offhand: bool,
    ) -> bool {
        if self.live_structures.is_empty() {
            return false;
        }
        let Some(host) = self.lan.as_ref() else {
            return false;
        };
        let g = &host.hub.guests[gi];
        if !host.hub.here(g) || g.spectator() {
            return false;
        }
        let (eye, look, player) = (g.eye(), view_vector(g.yaw, g.pitch), g.uuid);
        let reach = if g.creative() { 5.0 } else { 4.5 };
        let Some(level) = self.level(self.dim.id()) else {
            return false;
        };
        let end = [0, 1, 2].map(|k| eye[k] + look[k] * reach);
        let Some(hit) = self.level_clip_structures(level, eye, end) else {
            return false;
        };
        let distance = |p: [f64; 3]| (0..3).map(|k| (p[k] - eye[k]).powi(2)).sum::<f64>();
        if world_point.is_some_and(|p| distance(p) < distance(hit.location)) {
            return false;
        }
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
