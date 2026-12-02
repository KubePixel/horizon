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

impl Game<'_> {
    /// The outline of the carried block the window's crosshair is on, as world-space edges:
    /// the nearest block of the level's moving structures its aim meets within its block reach,
    /// when nearer than the world block it picks. The block's own outline edges, turned with
    /// its structure. A server's window holds the structures it was sent.
    pub(in crate::game) fn structure_outline(&self) -> Option<Vec<[f64; 6]>> {
        use horizon_core::geometry::Vec3;
        if self.live_structures.is_empty() {
            return None;
        }
        let (origin, dir) = self.aim()?;
        let start = Vec3::new(origin[0], origin[1], origin[2]);
        let end = Vec3::new(
            origin[0] + dir[0] * self.block_reach,
            origin[1] + dir[1] * self.block_reach,
            origin[2] + dir[2] * self.block_reach,
        );
        let mut best: Option<(f64, usize, [i32; 3])> = None;
        for index in 0..self.live_structures.len() {
            let live = &self.live_structures[index];
            if *live.dimension != *self.dim.id() {
                continue;
            }
            let Ok(geometry) = self.structure_geometry(index) else {
                continue;
            };
            let Some(hit) = geometry.clip(&live.carrier.transform(), start, end) else {
                continue;
            };
            let distance = start.distance_squared(hit.location);
            if best.is_none_or(|(nearest, ..)| distance < nearest) {
                let cell = hit.local_cell;
                best = Some((distance, index, [cell.x, cell.y, cell.z]));
            }
        }
        let (distance, index, local) = best?;
        if let Some(world) = self.pick() {
            let to: [f64; 3] = std::array::from_fn(|k| world.point[k] - origin[k]);
            if to.iter().map(|v| v * v).sum::<f64>() < distance {
                return None;
            }
        }
        let live = &self.live_structures[index];
        let cell = live.carrier.cells().iter().find(|cell| {
            let p = cell.pos();
            [i32::from(p.x()), i32::from(p.y()), i32::from(p.z())] == local
        })?;
        let state = self
            .pack
            .assets
            .registry
            .resolve(&horizon_world::chunk::BlockState {
                name: cell.name().to_owned(),
                properties: cell
                    .properties()
                    .iter()
                    .map(|(k, v)| (k.to_string(), v.to_string()))
                    .collect(),
            })
            .ok()?;
        let placed = live.carrier.transform();
        let corner = local.map(f64::from);
        let world = |x: f64, y: f64, z: f64| {
            let w = placed.to_world(Vec3::new(corner[0] + x, corner[1] + y, corner[2] + z));
            [w.x, w.y, w.z]
        };
        Some(
            self.res
                .facts()
                .get(state)
                .outline_edges
                .iter()
                .map(|e| {
                    let (a, b) = (world(e[0], e[1], e[2]), world(e[3], e[4], e[5]));
                    [a[0], a[1], a[2], b[0], b[1], b[2]]
                })
                .collect(),
        )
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
