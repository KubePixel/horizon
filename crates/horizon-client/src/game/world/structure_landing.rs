//! Landing a turned moving structure: the nearest quarter turn of its rotation, where each of
//! its cells goes and how a block state turns with it (`Game::level_land_structure`).
use horizon_core::geometry::{Direction, Vec3};
use horizon_world::carrier::contact::{RigidTransform, Rotation};
use horizon_world::worldgen::structure::Rotation as YTurn;

/// A cube rotation as the images of the three axes: `images[j]` is where `e_j` goes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct QuarterTurn([[i32; 3]; 3]);

const PERMUTATIONS: [([usize; 3], i32); 6] = [
    ([0, 1, 2], 1),
    ([1, 2, 0], 1),
    ([2, 0, 1], 1),
    ([0, 2, 1], -1),
    ([2, 1, 0], -1),
    ([1, 0, 2], -1),
];

impl QuarterTurn {
    /// The one of the cube's 24 rotations nearest `rotation` (the greatest trace of
    /// `turn^T * rotation`); a rotation halfway between two takes the first found.
    pub(super) fn nearest(rotation: Rotation) -> Self {
        let columns = [
            Vec3::new(1.0, 0.0, 0.0),
            Vec3::new(0.0, 1.0, 0.0),
            Vec3::new(0.0, 0.0, 1.0),
        ]
        .map(|axis| rotation.rotate(axis));
        let pick = |c: Vec3, axis: usize| [c.x, c.y, c.z][axis];
        let mut best = (f64::NEG_INFINITY, Self::IDENTITY);
        for (permutation, parity) in PERMUTATIONS {
            for signs in 0..8u8 {
                let sign = |j: usize| if signs >> j & 1 == 0 { 1 } else { -1 };
                // A proper rotation: the permutation's parity times the signs' is +1.
                if parity * sign(0) * sign(1) * sign(2) != 1 {
                    continue;
                }
                let mut images = [[0; 3]; 3];
                let mut score = 0.0;
                for j in 0..3 {
                    images[j][permutation[j]] = sign(j);
                    score += f64::from(sign(j)) * pick(columns[j], permutation[j]);
                }
                if score > best.0 {
                    best = (score, Self(images));
                }
            }
        }
        best.1
    }

    const IDENTITY: Self = Self([[1, 0, 0], [0, 1, 0], [0, 0, 1]]);

    /// The turn of an integer vector.
    pub(super) fn apply(self, v: [i32; 3]) -> [i32; 3] {
        let mut out = [0; 3];
        for (j, image) in self.0.iter().enumerate() {
            for axis in 0..3 {
                out[axis] += v[j] * image[axis];
            }
        }
        out
    }

    pub(super) fn is_identity(self) -> bool {
        self == Self::IDENTITY
    }

    /// The block cell holding the centre of local cell `cell` of a structure at `placement`
    /// once it is turned by `self` about its pivot: `t + c + turn(p + 1/2 - c)`, floored. None
    /// when it leaves the range block positions can take.
    pub(super) fn landing_cell(
        self,
        placement: RigidTransform,
        cell: [i32; 3],
    ) -> Option<[i32; 3]> {
        let (t, c) = (placement.translation(), placement.pivot());
        let d = [
            f64::from(cell[0]) + 0.5 - c.x,
            f64::from(cell[1]) + 0.5 - c.y,
            f64::from(cell[2]) + 0.5 - c.z,
        ];
        let mut out = [0; 3];
        for (axis, centre) in [t.x + c.x, t.y + c.y, t.z + c.z].into_iter().enumerate() {
            let turned: f64 = (0..3).map(|j| d[j] * f64::from(self.0[j][axis])).sum();
            let at = (centre + turned).floor();
            if !(-3.0e7..3.0e7).contains(&at) {
                return None;
            }
            out[axis] = at as i32;
        }
        Some(out)
    }

    /// The vanilla `Rotation` this is, when it only turns about Y (the turns `BlockState.rotate`
    /// is defined for): north goes where the turned north goes.
    pub(super) fn about_y(self) -> Option<YTurn> {
        if self.apply([0, 1, 0]) != [0, 1, 0] {
            return None;
        }
        let north = self.apply([0, 0, -1]);
        YTurn::ALL.into_iter().find(|turn| {
            let (x, z) = match turn.rotate_direction(Direction::North) {
                Direction::East => (1, 0),
                Direction::South => (0, 1),
                Direction::West => (-1, 0),
                _ => (0, -1),
            };
            [x, 0, z] == north
        })
    }

    /// `properties` of a block turned by `self`, for a turn about a horizontal axis, which
    /// vanilla's `BlockState.rotate` has no rules for: `facing` and `axis` follow the turn, and the
    /// connection properties (`north`, `east`, `south`, `west`, `up`, `down`) move to the face they
    /// turn to. Everything else (stair halves, rail shapes...) keeps its value; a connection set
    /// that would turn onto a face the block has no property for is left as it was.
    pub(super) fn turn_properties(self, properties: &mut [(String, String)]) {
        const NAMES: [(&str, [i32; 3]); 6] = [
            ("north", [0, 0, -1]),
            ("east", [1, 0, 0]),
            ("south", [0, 0, 1]),
            ("west", [-1, 0, 0]),
            ("up", [0, 1, 0]),
            ("down", [0, -1, 0]),
        ];
        let direction = |v: [i32; 3]| NAMES.iter().find(|(_, d)| *d == v).map(|(name, _)| *name);
        for (key, value) in properties.iter_mut() {
            match key.as_str() {
                "facing" => {
                    if let Some((_, d)) = NAMES.iter().find(|(name, _)| name == value)
                        && let Some(turned) = direction(self.apply(*d))
                    {
                        *value = turned.to_owned();
                    }
                }
                "axis" => {
                    let axis = ["x", "y", "z"].iter().position(|a| a == value);
                    if let Some(axis) = axis {
                        let mut unit = [0; 3];
                        unit[axis] = 1;
                        let turned = self.apply(unit);
                        if let Some(at) = turned.iter().position(|v| *v != 0) {
                            *value = ["x", "y", "z"][at].to_owned();
                        }
                    }
                }
                _ => {}
            }
        }
        let connected: Vec<usize> = properties
            .iter()
            .enumerate()
            .filter(|(_, (key, _))| NAMES.iter().any(|(name, _)| name == key))
            .map(|(i, _)| i)
            .collect();
        let target = |i: usize| {
            let (_, d) = NAMES.iter().find(|(name, _)| *name == properties[i].0)?;
            let to = direction(self.apply(*d))?;
            connected.iter().copied().find(|j| properties[*j].0 == to)
        };
        let moves: Option<Vec<(usize, usize)>> =
            connected.iter().map(|&i| Some((i, target(i)?))).collect();
        if let Some(moves) = moves {
            let old: Vec<String> = properties.iter().map(|(_, v)| v.clone()).collect();
            for (from, to) in moves {
                properties[to].1 = old[from].clone();
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn turned(axis: [f64; 3], degrees: f64) -> Rotation {
        Rotation::IDENTITY.then(
            Rotation::from_axis_angle(Vec3::new(axis[0], axis[1], axis[2]), degrees.to_radians())
                .unwrap(),
        )
    }
    fn props(list: &[(&str, &str)]) -> Vec<(String, String)> {
        list.iter()
            .map(|(k, v)| ((*k).into(), (*v).into()))
            .collect()
    }

    #[test]
    fn the_nearest_quarter_turn_rounds_an_arbitrary_angle() {
        let y = |degrees| QuarterTurn::nearest(turned([0.0, 1.0, 0.0], degrees));
        assert!(y(0.0).is_identity() && y(44.0).is_identity() && y(-44.0).is_identity());
        // A positive turn about Y takes +X to -Z (the placement's convention).
        assert_eq!(y(90.0).apply([1, 0, 0]), [0, 0, -1]);
        assert_eq!(y(46.0), y(90.0));
        assert_eq!(y(170.0).apply([1, 0, 0]), [-1, 0, 0]);
        assert_eq!(y(-100.0).apply([1, 0, 0]), [0, 0, 1]);
        let x = QuarterTurn::nearest(turned([1.0, 0.0, 0.0], 91.0));
        assert_eq!(x.apply([0, 1, 0]), [0, 0, 1]);
        assert_eq!(x.about_y(), None);
    }

    #[test]
    fn a_turn_about_y_is_the_vanilla_rotation_that_turns_north_where_it_goes() {
        let y = |degrees| QuarterTurn::nearest(turned([0.0, 1.0, 0.0], degrees)).about_y();
        assert_eq!(y(0.0), Some(YTurn::None));
        // +90 about Y: north to west, a counterclockwise quarter turn seen from above.
        assert_eq!(y(90.0), Some(YTurn::Counterclockwise90));
        assert_eq!(y(-90.0), Some(YTurn::Clockwise90));
        assert_eq!(y(180.0), Some(YTurn::Clockwise180));
    }

    #[test]
    fn cells_turn_about_the_pivot_and_land_in_the_block_holding_their_centre() {
        // A pivot at the centre of local cell (1,0,0), the structure's origin at world (10,64,10).
        let placement = RigidTransform::new(
            Vec3::new(10.0, 64.0, 10.0),
            Vec3::new(1.5, 0.5, 0.5),
            turned([0.0, 1.0, 0.0], 91.0),
        )
        .unwrap();
        let turn = QuarterTurn::nearest(placement.rotation());
        // The hub cell stays; its neighbour at local x=0 goes from -X of it to +Z of it.
        assert_eq!(turn.landing_cell(placement, [1, 0, 0]), Some([11, 64, 10]));
        assert_eq!(turn.landing_cell(placement, [0, 0, 0]), Some([11, 64, 11]));
        assert_eq!(turn.landing_cell(placement, [2, 0, 0]), Some([11, 64, 9]));
        // Unturned, a cell lands where it stood.
        let flat = RigidTransform::identity_at(Vec3::new(10.0, 64.0, 10.0)).unwrap();
        assert_eq!(
            QuarterTurn::IDENTITY.landing_cell(flat, [2, 1, 0]),
            Some([12, 65, 10])
        );
    }

    #[test]
    fn horizontal_turns_follow_facing_axis_and_connections() {
        // 90 degrees about X sends up to south and north to up.
        let turn = QuarterTurn::nearest(turned([1.0, 0.0, 0.0], 90.0));
        assert_eq!(turn.apply([0, 1, 0]), [0, 0, 1]);
        let mut p = props(&[("facing", "up"), ("axis", "y"), ("waterlogged", "false")]);
        turn.turn_properties(&mut p);
        assert_eq!(
            p,
            props(&[("facing", "south"), ("axis", "z"), ("waterlogged", "false")])
        );
        let mut fence = props(&[
            ("north", "true"),
            ("east", "false"),
            ("south", "false"),
            ("up", "false"),
            ("down", "false"),
            ("west", "false"),
        ]);
        turn.turn_properties(&mut fence);
        let value = |key: &str| fence.iter().find(|(k, _)| k == key).unwrap().1.clone();
        assert_eq!(value("up"), "true");
        assert_eq!(value("north"), "false");
        // A wall has no `down`: turning its `up` onto south and `north` onto up has nowhere to go.
        let mut wall = props(&[
            ("north", "low"),
            ("east", "none"),
            ("south", "none"),
            ("up", "true"),
            ("west", "none"),
        ]);
        turn.turn_properties(&mut wall);
        assert_eq!(
            wall,
            props(&[
                ("north", "low"),
                ("east", "none"),
                ("south", "none"),
                ("up", "true"),
                ("west", "none")
            ])
        );
    }
}
