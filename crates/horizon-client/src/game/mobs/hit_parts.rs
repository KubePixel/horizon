//! Multipart entities (NeoForge's `IEntityExtension.isMultipartEntity` and `getParts`): a mod entity
//! type's `EntityPart::hit_parts` declares hitbox parts, the game asks them once a tick, and a ray,
//! a melee blow and a projectile can hit a part's box where the parent's own is missed. The blow
//! goes to the parent, `EntityPart::hurt_part` told which part took it. Both sides of a
//! Horizon-to-Horizon game run the declaration on the replicated parent, so nothing else crosses
//! the wire; a vanilla client sees the parent alone. Parts take precedence over the parent's box.
use super::Game;
use horizon_client::mobs::Mob;
use horizon_core::geometry::{Aabb, Vec3};
use mod_api::content::crash::{ModCall, enter_native_mod};

/// Per axis, how far `point` lies outside `b` (a projectile's hit point sits on a box inflated by
/// its margin).
fn gap(b: Aabb, p: [f64; 3]) -> f64 {
    let (lo, hi) = (b.min_position(), b.max_position());
    [(lo.x, hi.x), (lo.y, hi.y), (lo.z, hi.z)]
        .iter()
        .zip(p)
        .map(|(&(lo, hi), p)| (lo - p).max(p - hi).max(0.0))
        .fold(0.0, f64::max)
}

impl Game<'_> {
    /// Asks each mob's type's parts for its hitbox parts and keeps the hittable ones as world
    /// boxes on the mob. A type with no part costs one table lookup; nothing at all while no
    /// entity part is installed.
    pub(super) fn sync_hit_parts(&mut self) {
        if !mod_api::__private::has_entity_parts() {
            return;
        }
        let parts = mod_api::__private::entity_parts();
        let mut answers = Vec::new();
        for (i, m) in self.mobs.iter().enumerate() {
            let list = parts.entity_parts(&m.kind.id);
            if list.is_empty() {
                continue;
            }
            let mut boxes = Vec::new();
            if let (true, Some(entity)) = (m.alive() && !m.removed, self.entity(m.id)) {
                for attached in list {
                    let _guard = enter_native_mod(ModCall {
                        id: attached.mod_id(),
                        hook: "hit_parts",
                        part: Some(attached.type_name()),
                    });
                    for part in attached.part().hit_parts(self, entity) {
                        let finite = part.offset.iter().all(|v| v.is_finite())
                            && part.width.is_finite()
                            && part.height.is_finite();
                        if !part.hittable || !finite || part.width < 0.0 || part.height < 0.0 {
                            continue;
                        }
                        let (x, y, z) = (
                            m.position.x + part.offset[0],
                            m.position.y + part.offset[1],
                            m.position.z + part.offset[2],
                        );
                        let w = part.width / 2.0;
                        let b = Aabb::new(
                            Vec3::new(x - w, y, z - w),
                            Vec3::new(x + w, y + part.height, z + w),
                        );
                        boxes.push((part.name, b));
                    }
                }
            }
            answers.push((i, boxes));
        }
        for (i, boxes) in answers {
            self.mobs[i].extra.hit_parts = boxes;
        }
    }

    /// The nearest hit part box a ray meets within `reach`: how far along it and the part's name.
    pub(super) fn mob_part_ray(
        m: &Mob,
        eye: [f64; 3],
        dir: [f64; 3],
        reach: f64,
    ) -> Option<(f64, &str)> {
        m.extra
            .hit_parts
            .iter()
            .filter_map(|(name, b)| super::ray_box(eye, dir, reach, *b).map(|t| (t, &**name)))
            .min_by(|a, b| a.0.total_cmp(&b.0))
    }

    /// The part of mob `id` a projectile that stopped at `point` struck: the nearest box within
    /// `margin` of it (the projectile's hit margin), none when it met the parent's own box only.
    pub(super) fn mob_part_at(&self, id: u32, point: [f64; 3], margin: f64) -> Option<String> {
        let m = self.mobs.iter().find(|m| m.id == id)?;
        m.extra
            .hit_parts
            .iter()
            .map(|(name, b)| (gap(*b, point), name))
            .filter(|(gap, _)| *gap <= margin + 1e-6)
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .map(|(_, name)| name.clone())
    }

    /// What `amount` of a projectile's damage to mob `id` becomes once the struck hit part's
    /// `hurt_part` answered, none when a part cancelled the hit. The part is the box within the
    /// projectile's own hit margin of where it stopped; no part, or no damage to scale (a snowball's
    /// 0), leaves `amount`.
    pub(in crate::game) fn projectile_part_amount(
        &self,
        projectile: &horizon_client::projectiles::Projectile,
        id: u32,
        amount: f32,
    ) -> Option<f32> {
        let p = projectile.position;
        self.part_amount_at(id, [p.x, p.y, p.z], projectile.hit_margin(), amount)
    }

    /// `projectile_part_amount` for a shot stopped at `point` with hit margin `margin`.
    pub(in crate::game) fn part_amount_at(
        &self,
        id: u32,
        point: [f64; 3],
        margin: f64,
        amount: f32,
    ) -> Option<f32> {
        let part = (amount > 0.0)
            .then(|| self.mobs.iter().position(|m| m.id == id))
            .flatten()
            .filter(|&i| !self.mobs[i].extra.hit_parts.is_empty())
            .and_then(|i| {
                let part = self.mob_part_at(id, point, margin)?;
                Some((i, part))
            });
        let Some((index, part)) = part else {
            return Some(amount);
        };
        let (scaled, cancelled) = self.part_hurt(index, &part, amount);
        (!cancelled).then_some(scaled)
    }

    /// The part a melee blow from the aim struck on mob `index`.
    pub(super) fn melee_part(&self, index: usize) -> Option<String> {
        let m = self
            .mobs
            .get(index)
            .filter(|m| !m.extra.hit_parts.is_empty())?;
        let (eye, dir) = self.aim()?;
        Self::mob_part_ray(m, eye, dir, self.entity_reach + 1.0).map(|(_, name)| name.to_owned())
    }

    /// What mob `index`'s parts make of `amount` for a hit on part `part`: the damage after each
    /// part's `hurt_part` (a type with none leaves it), and whether a part cancelled the hit.
    pub(super) fn part_hurt(&self, index: usize, part: &str, amount: f32) -> (f32, bool) {
        let m = &self.mobs[index];
        let parts = mod_api::__private::entity_parts();
        let list = parts.entity_parts(&m.kind.id);
        let Some(entity) = self.entity(m.id).filter(|_| !list.is_empty()) else {
            return (amount, false);
        };
        let mut amount = amount;
        for attached in list {
            let _guard = enter_native_mod(ModCall {
                id: attached.mod_id(),
                hook: "hurt_part",
                part: Some(attached.type_name()),
            });
            amount = attached.part().hurt_part(self, entity, part, amount);
            if amount.is_nan() || amount <= 0.0 {
                return (0.0, true);
            }
        }
        (amount, false)
    }

    /// The box a click on mob `m` can land in: its own and every hit part's, joined.
    pub(in crate::game) fn mob_pick_bounds(m: &Mob) -> Aabb {
        m.extra.hit_parts.iter().fold(m.bounds(), |all, (_, b)| {
            let (lo, hi) = (all.min_position(), all.max_position());
            let (blo, bhi) = (b.min_position(), b.max_position());
            Aabb::new(
                Vec3::new(lo.x.min(blo.x), lo.y.min(blo.y), lo.z.min(blo.z)),
                Vec3::new(hi.x.max(bhi.x), hi.y.max(bhi.y), hi.z.max(bhi.z)),
            )
        })
    }
}
