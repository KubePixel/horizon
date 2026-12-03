use super::*;

impl Game<'_> {
    /// `IFallableExtension.fallingTick` on a client copy: the falling block of `state` at
    /// `position` (moving `velocity`) ticked and is still falling. Client-side, read-only.
    pub(in crate::game) fn client_falling_ticked(
        &mut self,
        state: BlockStateId,
        position: [f64; 3],
        velocity: [f64; 3],
    ) {
        if !crate::game::api_values::block_state::block_listens(
            mod_api::HookId::ClientFallingTick,
            state,
        ) {
            return;
        }
        let pos = BlockPos::new(
            position[0].floor() as i32,
            position[1].floor() as i32,
            position[2].floor() as i32,
        );
        self.native_client_falling_tick(super::fire::ClientFallingTickCall {
            state,
            pos,
            position,
            velocity,
        });
    }

    pub(in crate::game) fn native_client_falling_tick(
        &mut self,
        call: super::fire::ClientFallingTickCall,
    ) {
        self.fire_client_falling_tick(call);
    }
}
