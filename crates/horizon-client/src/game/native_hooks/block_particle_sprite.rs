use super::*;

impl Game<'_> {
    /// The parts of the block `state` at `pos` may change the sprite its terrain particles use.
    pub(in crate::game) fn block_particle_sprite_at(&self, state: BlockStateId, pos: [i32; 3], sprite: &mut String) {
        if !crate::game::api_values::block_state::block_listens(
            mod_api::HookId::BlockParticleSprite,
            state,
        ) {
            return;
        }
        let mut answer = sprite.clone();
        self.native_block_particle_sprite(super::fire::BlockParticleSpriteCall {
            state,
            pos: horizon_core::position::BlockPos::new(pos[0], pos[1], pos[2]),
            sprite: &mut answer,
        });
        if !answer.is_empty() {
            *sprite = answer;
        }
    }

    pub(in crate::game) fn native_block_particle_sprite(&self, call: super::fire::BlockParticleSpriteCall<'_>) {
        self.fire_block_particle_sprite(call);
    }
}
