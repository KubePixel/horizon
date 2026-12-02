//! Drawing the moving structures (design slice 8): each live structure of the level in place,
//! cell by cell at its placement, as a carried block is drawn (`moving_block_vertices`), turned
//! with it. A window draws the structures its server shows it the same way (they are its live
//! structures).
// shortcut: rebuilt each frame; block-entity renderers that take only the state and saved
// data are drawn (chests closed, signs with text, beds, ...), not banners (layers), skulls
// (profiles) or animated ones (lids opening), until slice 8 adds cached meshes and local
// block-entity contexts.
// shortcut: a frame interpolates within the tick a placement arrived in; a server sending
// placements less often than each tick shows them as steps.
use super::Game;
use horizon_client_render::render_geometry::Vertex;
use horizon_world::carrier::contact::RigidTransform;

/// The camera-relative matrix that draws a block model of the structure's local cell `local`
/// where `placed` puts it: `t + c + R(local + v - c) - camera` for a model point `v`.
fn cell_matrix(placed: RigidTransform, local: [f64; 3], camera: glam::DVec3) -> glam::DMat4 {
    let (t, c) = (placed.translation(), placed.pivot());
    let [w, x, y, z] = placed.rotation().components();
    let pivot = glam::DVec3::new(c.x, c.y, c.z);
    glam::DMat4::from_translation(glam::DVec3::new(t.x, t.y, t.z) + pivot - camera)
        * glam::DMat4::from_quat(glam::DQuat::from_xyzw(x, y, z, w))
        * glam::DMat4::from_translation(glam::DVec3::from_array(local) - pivot)
}

/// The placement `alpha` (0..1) of the way from `from` to `to`: translation and pivot straight,
/// the rotation along the shortest arc. `to` when the blend is out of bounds.
fn between(from: RigidTransform, to: RigidTransform, alpha: f64) -> RigidTransform {
    use horizon_core::geometry::Vec3;
    use horizon_world::carrier::contact::Rotation;
    let alpha = alpha.clamp(0.0, 1.0);
    let lerp = |a: Vec3, b: Vec3| {
        Vec3::new(
            a.x + (b.x - a.x) * alpha,
            a.y + (b.y - a.y) * alpha,
            a.z + (b.z - a.z) * alpha,
        )
    };
    let quat = |r: Rotation| {
        let [w, x, y, z] = r.components();
        glam::DQuat::from_xyzw(x, y, z, w)
    };
    let q = quat(from.rotation()).slerp(quat(to.rotation()), alpha);
    Rotation::from_components(q.w, q.x, q.y, q.z)
        .and_then(|r| {
            RigidTransform::new(
                lerp(from.translation(), to.translation()),
                lerp(from.pivot(), to.pivot()),
                r,
            )
        })
        .unwrap_or(to)
}

impl Game<'_> {
    /// A tick begins: each live structure is drawn from where it stands now.
    pub(super) fn begin_structure_frames(&mut self) {
        for live in &mut self.live_structures {
            live.drawn_from = live.carrier.transform();
        }
    }

    /// The level in place's live structures' blocks, camera-relative, `alpha` of the way from
    /// their placement when this tick began to their placement now.
    pub(in crate::game) fn live_structure_geometry(
        &self,
        camera: glam::DVec3,
        alpha: f64,
        out: &mut Vec<Vertex>,
    ) {
        let start = out.len();
        let registry = self.pack.assets.registry;
        for live in &self.live_structures {
            if *live.dimension != *self.dim.id() {
                continue;
            }
            let placed = between(live.drawn_from, live.carrier.transform(), alpha);
            for cell in live.carrier.cells() {
                let Ok(state) = registry.resolve(&horizon_world::chunk::BlockState {
                    name: cell.name().to_owned(),
                    properties: cell
                        .properties()
                        .iter()
                        .map(|(k, v)| (k.to_string(), v.to_string()))
                        .collect(),
                }) else {
                    continue;
                };
                let l = cell.pos();
                let local = [f64::from(l.x()), f64::from(l.y()), f64::from(l.z())];
                // Tinted and lit as the world cell its centre is in.
                let centre = placed.to_world(horizon_core::geometry::Vec3::new(
                    local[0] + 0.5,
                    local[1] + 0.5,
                    local[2] + 0.5,
                ));
                let seed = horizon_core::position::BlockPos::new(
                    centre.x.floor() as i32,
                    centre.y.floor() as i32,
                    centre.z.floor() as i32,
                );
                let m = cell_matrix(placed, local, camera).as_mat4();
                self.block_vertices_at(state, seed, m, out);
                if self.res.block_entity_render().renders(state.0) {
                    let sign = super::carrier_transfers::cell_data(cell).map(|data| {
                        let mut sign = horizon_client::signs::SignData {
                            hanging: cell.name().ends_with("hanging_sign"),
                            ..Default::default()
                        };
                        sign.decode(&horizon_core::nbt::Tag::Compound(data));
                        sign
                    });
                    let light = self.world.light(seed.x, seed.y, seed.z);
                    self.special_block_model_with(state, m, light, sign.as_ref(), out);
                }
            }
        }
        self.lit_block_entity(start..out.len());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use horizon_core::geometry::Vec3;
    use horizon_world::carrier::contact::Rotation;

    /// Halfway between two placements is halfway along, turned half as far; the ends are
    /// the placements themselves.
    #[test]
    fn a_frame_draws_between_two_placements() {
        let at = |x: f64, degrees: f64| {
            let r = Rotation::from_axis_angle(Vec3::new(0.0, 1.0, 0.0), degrees.to_radians());
            RigidTransform::new(
                Vec3::new(x, 64.0, 0.0),
                Vec3::new(0.5, 0.0, 0.5),
                r.unwrap(),
            )
            .unwrap()
        };
        let (from, to) = (at(10.0, 0.0), at(12.0, 4.0));
        assert_eq!(between(from, to, 0.0), from);
        assert_eq!(between(from, to, 1.0), to);
        let half = between(from, to, 0.5);
        let expected = at(11.0, 2.0);
        assert!((half.translation().x - 11.0).abs() < 1e-12);
        let (a, b) = (
            half.rotation().components(),
            expected.rotation().components(),
        );
        assert!((0..4).all(|i| (a[i] - b[i]).abs() < 1e-9), "{a:?} vs {b:?}");
        assert_eq!(between(from, to, 7.0), to, "clamped");
    }

    /// A model corner lands where the placement puts that local point, turned or not.
    #[test]
    fn a_cell_is_drawn_where_its_structure_puts_it() {
        let camera = glam::DVec3::new(3.0, 60.0, -2.0);
        let turned = Rotation::from_axis_angle(Vec3::new(0.0, 1.0, 0.0), 0.7).unwrap();
        for placed in [
            RigidTransform::identity_at(Vec3::new(10.0, 64.0, 10.0)).unwrap(),
            RigidTransform::new(
                Vec3::new(10.0, 64.0, 10.0),
                Vec3::new(1.5, 0.0, 0.5),
                turned,
            )
            .unwrap(),
        ] {
            let local = [2.0, 1.0, -1.0];
            let m = cell_matrix(placed, local, camera);
            for corner in [[0.0, 0.0, 0.0], [1.0, 1.0, 1.0], [1.0, 0.0, 0.25]] {
                let drawn = m.transform_point3(glam::DVec3::from_array(corner)) + camera;
                let world = placed.to_world(Vec3::new(
                    local[0] + corner[0],
                    local[1] + corner[1],
                    local[2] + corner[2],
                ));
                assert!(
                    (drawn - glam::DVec3::new(world.x, world.y, world.z)).length() < 1e-9,
                    "{drawn:?} vs {world:?}"
                );
            }
        }
    }
}
