use super::*;
use horizon_core::position::BlockPos;

impl Game<'_> {
    /// `IBucketPickupExtension.getPickupSound(BlockState)`: the sound a bucket plays picking up
    /// from `state` at `pos`, once vanilla's is `sound`. With no part on the state it is
    /// `sound` untouched.
    pub(in crate::game) fn block_bucket_pickup_sound(
        &self,
        state: BlockStateId,
        pos: [i32; 3],
        sound: &str,
    ) -> String {
        if !crate::game::api_values::block_state::block_listens(
            mod_api::HookId::BucketPickupSound,
            state,
        ) {
            return sound.to_owned();
        }
        let Ok(mut id) = mod_api::Identifier::parse(sound) else {
            return sound.to_owned();
        };
        self.native_bucket_pickup_sound(super::fire::BucketPickupSoundCall {
            state,
            pos: BlockPos::new(pos[0], pos[1], pos[2]),
            sound: &mut id,
        });
        id.to_string()
    }

    pub(in crate::game) fn native_bucket_pickup_sound(
        &self,
        call: super::fire::BucketPickupSoundCall<'_>,
    ) {
        self.fire_bucket_pickup_sound(call);
    }
}
