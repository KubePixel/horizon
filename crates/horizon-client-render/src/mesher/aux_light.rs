//! Aux light (`docs/design/mod-api/model-data.md`, slice 7): the extra block light a mod block
//! entity gives off (`block_aux_light`), read from the snapshot the mesh job captured and folded
//! into the padded light the mesher samples, as a block light of that level would be.
//!
//! shortcut: the spread is a flood over the padded section (the section and a two-block rim), one
//! level a block through cells that are not solid; a source outside the rim enters at the rim
//! by distance alone, not blocked by walls out there. The light engine, spawning and the server
//! never see it. Upgrade to an engine emitter (`Chunk::dynamic_emission`'s path) when exact
//! occlusion across sections matters.
use super::{B, P, Padded, pi};

/// Raises `pad`'s block light to the aux light of the sources in `region`; a region with none
/// costs one test per captured section.
pub(super) fn apply(pad: &mut Padded, region: &crate::model_data::ModelDataRegion, solid: &[bool]) {
    let (ox, oy, oz) = region.origin();
    let (bx, by, bz) = (ox * 16, region.min_y() + oy * 16, oz * 16);
    let mut level = Vec::new();
    let mut buckets: [Vec<[i32; 3]>; 16] = Default::default();
    let range = -B..16 + B;
    region.for_each_aux(|[x, y, z], l| {
        if level.is_empty() {
            level.resize(P * P * P, 0u8);
        }
        let at = [x - bx, y - by, z - bz];
        if at.iter().all(|c| range.contains(c)) {
            let i = pi(at[0], at[1], at[2]);
            if level[i] < l {
                level[i] = l;
                buckets[usize::from(l)].push(at);
            }
            return;
        }
        // Outside the padded cube: reach its surface by distance alone.
        for cy in range.clone() {
            for cz in range.clone() {
                for cx in range.clone() {
                    let surface = [cx, cy, cz].iter().any(|c| *c == -B || *c == 16 + B - 1);
                    if !surface {
                        continue;
                    }
                    let d = (cx - at[0]).abs() + (cy - at[1]).abs() + (cz - at[2]).abs();
                    let v = i32::from(l) - d;
                    let i = pi(cx, cy, cz);
                    if v > 0 && i32::from(level[i]) < v {
                        level[i] = v as u8;
                        buckets[v as usize].push([cx, cy, cz]);
                    }
                }
            }
        }
    });
    if level.is_empty() {
        return;
    }
    for l in (2..=15usize).rev() {
        let cells = std::mem::take(&mut buckets[l]);
        for [x, y, z] in cells {
            if usize::from(level[pi(x, y, z)]) != l {
                continue;
            }
            for [dx, dy, dz] in [
                [1, 0, 0],
                [-1, 0, 0],
                [0, 1, 0],
                [0, -1, 0],
                [0, 0, 1],
                [0, 0, -1],
            ] {
                let n = [x + dx, y + dy, z + dz];
                if !n.iter().all(|c| range.contains(c)) {
                    continue;
                }
                let i = pi(n[0], n[1], n[2]);
                if solid[pad.blocks[i] as usize] || usize::from(level[i]) + 1 >= l {
                    continue;
                }
                level[i] = (l - 1) as u8;
                buckets[l - 1].push(n);
            }
        }
    }
    for (light, &aux) in pad.light.iter_mut().zip(&level) {
        if aux > *light & 15 {
            *light = *light & 0xF0 | aux;
        }
    }
}
