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
