//! Adapt a freshly baked item model to the native `modify_baked_item_model` hook.
use horizon_assets::{
    bake::{ModelQuad, facing},
    item_bake::BakedItemModel,
    model::{Direction, Material},
};
use mod_api::{
    __private::{
        ModPhase, PhaseOwner,
        built::{BakedItemQuadsAccess, baked_model_quad},
        game::RegistrationContextNew,
    },
    BakedItemQuads, BakedModelEditError, BakedModelQuad, Direction as ApiDirection, HookId,
    NewBakedQuad, RegistrationContext,
};

/// The client-only hook target. Its quads' borrow ends before the model is cached.
#[inline(never)]
pub fn native_modify_baked_item_model(
    context: &RegistrationContext,
    model: &str,
    quads: &mut BakedItemQuads<'_>,
) {
    mod_api::dispatch_modify_baked_item_model(context, model, quads);
}

/// Let listening mods read and extend `baked`, the item model `model` just baked.
pub(super) fn modify(model: &str, baked: &mut BakedItemModel) {
    if !mod_api::__private::listened(HookId::ModifyBakedItemModel) {
        return;
    }
    let _phase = PhaseOwner::scope(ModPhase::Registration);
    native_modify_baked_item_model(
        &RegistrationContext::new(),
        model,
        &mut BakedItemQuads::new(&mut Candidate(baked)),
    );
}

struct Candidate<'a>(&'a mut BakedItemModel);

impl BakedItemQuadsAccess for Candidate<'_> {
    fn quad_count(&self) -> usize {
        self.0.quads.len()
    }

    fn quad(&self, index: usize) -> BakedModelQuad<'_> {
        let quad = &self.0.quads[index];
        baked_model_quad(
            &quad.positions,
            &quad.uv,
            &quad.material.sprite,
            api_direction(quad.facing),
            quad.cull.map(api_direction),
            (quad.tint_index >= 0).then_some(quad.tint_index),
            quad.shade,
            quad.shade_direction_override.map(api_direction),
            quad.ambient_occlusion,
            quad.color,
            quad.light,
        )
    }

    fn add(&mut self, quad: NewBakedQuad) -> Result<(), BakedModelEditError> {
        if !quad.positions.iter().flatten().all(|v| v.is_finite())
            || !quad.uvs.iter().flatten().all(|v| (0.0..=1.0).contains(v))
            || quad.light.iter().any(|&l| l > 15)
        {
            return Err(BakedModelEditError::InvalidGeometry);
        }
        let facing = facing(&quad.positions).ok_or(BakedModelEditError::InvalidGeometry)?;
        self.0.quads.push(ModelQuad {
            positions: quad.positions,
            uv: quad.uvs,
            facing,
            cull: None,
            material: Material {
                sprite: quad.sprite,
                force_translucent: false,
            },
            tint_index: quad.tint_index.unwrap_or(-1),
            shade_direction_override: None,
            light_emission: 0,
            light: quad.light,
            color: None,
            ambient_occlusion: None,
            render_type: None,
            shade: true,
        });
        Ok(())
    }

    fn set_light(&mut self, index: usize, light: [u8; 2]) -> Result<(), BakedModelEditError> {
        if light.iter().any(|&l| l > 15) {
            return Err(BakedModelEditError::InvalidGeometry);
        }
        let quad = self
            .0
            .quads
            .get_mut(index)
            .ok_or(BakedModelEditError::UnknownQuad)?;
        quad.light = light;
        Ok(())
    }
}

#[cfg(test)]
mod set_light_tests {
    use super::*;

    /// A quad's light is set in place, as `LightCoordsUtil.FULL_BRIGHT` (15, 15) for a glowing
    /// layer; a level past 15 or an index past the quads changes nothing.
    #[test]
    fn set_light_changes_one_quad_and_refuses_bad_input() {
        let mut baked = BakedItemModel {
            quads: Vec::new(),
            uses_block_light: false,
            particle: Material {
                sprite: "minecraft:item/stick".into(),
                force_translucent: false,
            },
            transforms: Default::default(),
        };
        let mut quads = Candidate(&mut baked);
        for z in [0.0, 1.0] {
            quads
                .add(NewBakedQuad {
                    positions: [[0.0, 0.0, z], [1.0, 0.0, z], [1.0, 1.0, z], [0.0, 1.0, z]],
                    uvs: [[0.0, 1.0], [1.0, 1.0], [1.0, 0.0], [0.0, 0.0]],
                    sprite: "minecraft:item/stick".into(),
                    tint_index: None,
                    light: [0, 0],
                })
                .unwrap();
        }
        assert_eq!(quads.set_light(1, [15, 15]), Ok(()));
        assert_eq!(
            quads.set_light(0, [16, 0]),
            Err(BakedModelEditError::InvalidGeometry)
        );
        assert_eq!(
            quads.set_light(2, [15, 15]),
            Err(BakedModelEditError::UnknownQuad)
        );
        assert_eq!(
            baked.quads.iter().map(|q| q.light).collect::<Vec<_>>(),
            [[0, 0], [15, 15]]
        );
    }
}

fn api_direction(direction: Direction) -> ApiDirection {
    match direction {
        Direction::Down => ApiDirection::Down,
        Direction::Up => ApiDirection::Up,
        Direction::North => ApiDirection::North,
        Direction::South => ApiDirection::South,
        Direction::West => ApiDirection::West,
        Direction::East => ApiDirection::East,
    }
}
