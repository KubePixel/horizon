use super::*;
use horizon_client::world::ShapeOverride;
use horizon_core::geometry::{Aabb, ShapeOp, Vec3, VoxelShape};
use std::sync::Arc;

impl GameLevel<'_> {
    /// The parts of `state` at `pos` may answer the block's outline and collision from the
    /// blocks around it. Both sides; the level is read-only.
    #[inline(never)]
    pub(in crate::game) fn native_block_shape(
        &self,
        pos: BlockPos,
        state: BlockStateId,
        shape: &mut Option<mod_api::BlockShape>,
    ) {
        self.fire_block_shape(pos, state, shape);
    }
}

/// The boxes as one shape, or None for a non-finite, inverted or out-of-cell box.
fn shape_of(boxes: &[[f64; 6]]) -> Option<VoxelShape> {
    let mut shape = VoxelShape::empty();
    for b in boxes {
        let inside = b.iter().all(|v| v.is_finite() && (0.0..=1.0).contains(v));
        if !inside || b[0] >= b[3] || b[1] >= b[4] || b[2] >= b[5] {
            return None;
        }
        let part = VoxelShape::from_box(Aabb::new(
            Vec3::new(b[0], b[1], b[2]),
            Vec3::new(b[3], b[4], b[5]),
        ))
        .ok()?;
        shape = shape.join_unoptimized(&part, ShapeOp::OR).ok()?;
    }
    Some(shape)
}

impl Game<'_> {
    /// The tick-end pass of `block_shape`: each queued position whose block has a part is asked
    /// once, and its answer stored (a refused or absent answer, or a block with no part, clears
    /// the cell's), so collision and the outline read it until a neighbour changes.
    pub(in crate::game) fn flush_shape_requests(&mut self) {
        if self.world.shape_requests.is_empty() {
            return;
        }
        let requests = std::mem::take(&mut self.world.shape_requests);
        let asked: Vec<([i32; 3], BlockStateId)> = requests
            .into_iter()
            .filter(|&(x, y, z)| self.world.is_loaded_at(x, y, z))
            .map(|(x, y, z)| ([x, y, z], self.world.block(x, y, z)))
            .collect();
        let mut answers = Vec::with_capacity(asked.len());
        self.with_level(|_, level, _| {
            for &(at, state) in &asked {
                let mut shape = None;
                if crate::game::api_values::block_state::block_listens(
                    mod_api::HookId::BlockShape,
                    state,
                ) {
                    let pos = BlockPos::new(at[0], at[1], at[2]);
                    if let Err(error) = horizon_client::crash::contain(|| {
                        level.native_block_shape(pos, state, &mut shape);
                    }) {
                        log::warn!("block_shape callback failed: {error}");
                        shape = None;
                    }
                }
                answers.push((at, shape));
            }
        });
        for (at, answer) in answers {
            let resolved = answer.and_then(|answer| {
                let outline = shape_of(&answer.outline);
                let collision = match &answer.collision {
                    Some(boxes) => shape_of(boxes),
                    None => outline.clone(),
                };
                match (outline, collision) {
                    (Some(_), Some(collision)) => Some(Arc::new(ShapeOverride {
                        outline: answer.outline,
                        collision,
                    })),
                    _ => {
                        log::warn!("block_shape at {at:?} refused: a box is not inside its cell");
                        None
                    }
                }
            });
            match resolved {
                Some(resolved) => {
                    self.world.shape_overrides.insert(at, resolved);
                }
                None => {
                    self.world.shape_overrides.remove(&at);
                }
            }
        }
    }
}
