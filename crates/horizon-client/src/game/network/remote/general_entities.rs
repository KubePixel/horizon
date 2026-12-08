//! The mods' general entities (`Registrar::declare_general_entity`) on a remote client: each
//! tracked one keeps the pose its type's renderer draws (`general_entity_geometry`), eased to the
//! server's moves over three ticks as the other entities without a handler of their own (`lerps`).

use super::*;

/// A tracked general entity's pose: `Entity`'s `xo`/`x` and `yRotO`/`yRot` for a frame to blend.
pub(in crate::game) struct GeneralPose {
    /// The type's frozen catalog slot.
    pub(in crate::game) slot: usize,
    pub(in crate::game) position: [f64; 3],
    /// Where it stood when the last tick began.
    pub(in crate::game) previous: [f64; 3],
    /// Yaw and pitch in degrees.
    pub(in crate::game) rotation: [f32; 2],
    pub(in crate::game) previous_rotation: [f32; 2],
    /// `tickCount`: client ticks since it was added.
    pub(in crate::game) age: u32,
}

impl GeneralPose {
    /// The pose of an entity of type `kind` added at `position`, turned to `rotation`: none
    /// unless `kind` is a mod's general type.
    pub(super) fn spawned(kind: &str, position: [f64; 3], rotation: [f32; 2]) -> Option<Self> {
        let slot = crate::game::general::general_type_catalog().slot(kind)?;
        Some(Self {
            slot,
            position,
            previous: position,
            rotation,
            previous_rotation: rotation,
            age: 0,
        })
    }

    /// One client tick: `setOldPosAndRot`, then a step of `lerp` (1/remaining of the way).
    fn tick(&mut self, lerp: Option<&mut Lerp>) {
        self.previous = self.position;
        self.previous_rotation = self.rotation;
        self.age += 1;
        let Some(l) = lerp.filter(|l| l.steps > 0) else {
            return;
        };
        let n = l.steps as f64;
        for (at, target) in self.position.iter_mut().zip(l.target) {
            *at += (target - *at) / n;
        }
        if let Some((yaw, pitch)) = l.rotation {
            self.rotation[0] += wrap_degrees(yaw - self.rotation[0]) / n as f32;
            self.rotation[1] += (pitch - self.rotation[1]) / n as f32;
        }
        l.steps -= 1;
    }
}

impl Game<'_> {
    /// The tracked general entities' client tick, stepping their `lerps`.
    pub(super) fn tick_remote_general_entities(&mut self, lerps: &mut HashMap<i32, Lerp>) {
        // shortcut: walks every tracked entity, only while a mod declared a general type; keep
        // the general ids apart if servers track many entities with general types declared.
        if mod_api::__private::general_entity_type_declarations().is_empty() {
            return;
        }
        let Some(r) = self.remote.as_mut() else {
            return;
        };
        for (id, t) in &mut r.entities {
            if let Some(pose) = t.general.as_mut() {
                pose.tick(lerps.get_mut(id));
            }
        }
    }

    /// The tracked general entities and their poses, by network id.
    pub(in crate::game) fn remote_general_poses(
        &self,
    ) -> impl Iterator<Item = (i32, &GeneralPose)> {
        (self.remote.iter())
            .flat_map(|r| r.entities.iter())
            .filter_map(|(id, t)| Some((*id, t.general.as_ref()?)))
    }
}
