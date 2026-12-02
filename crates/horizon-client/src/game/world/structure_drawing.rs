//! Drawing the moving structures (design slice 8): each live structure of the level in place,
//! cell by cell at its placement, as a carried block is drawn (`moving_block_vertices`), turned
//! with it. A window draws the structures its server shows it the same way (they are its live
//! structures).
// shortcut: drawn at the latest placement, rebuilt each frame and without block-entity
// renderers (a chest's body), until slice 8 adds interpolation, cached meshes and local
// block-entity contexts.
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

impl Game<'_> {
    /// The level in place's live structures' blocks, camera-relative.
    pub(super) fn live_structure_geometry(&self, camera: glam::DVec3, out: &mut Vec<Vertex>) {
        let start = out.len();
        let registry = self.pack.assets.registry;
        for live in &self.live_structures {
            if *live.dimension != *self.dim.id() {
                continue;
            }
            let placed = live.carrier.transform();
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
