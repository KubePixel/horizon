//! The `bucket_pickup_sound` hook: declarations the mod API generator reads (see `hooks/mod.rs`).

pub trait Hooks {
    /// The sound a bucket plays as it picks up from the block state this part is attached to
    /// (`IBucketPickupExtension.getPickupSound(BlockState)`, asked of the block a player's empty
    /// bucket collected a fluid from: a fluid source, a waterlogged block, a bubble column).
    /// `state` is the block's state before the pickup and `pos` its position; `sound` starts with
    /// the sound vanilla plays (the filled bucket's fluid's: `minecraft:item.bucket.fill`, a mod
    /// fluid's declared pickup sound) and a part may set another sound event id. Only the player's
    /// own bucket use asks it; a dispenser and the fluid host calls keep the fluid's sound. With
    /// no part attached to the state, the owning game checks the hook subscription before any
    /// conversion, so the cost is one table lookup. Diverges from upstream: it is not asked of
    /// the fluid.
    #[hook(
        side = "both",
        contract = "listen",
        scope = "block",
        key = "state",
        host = "read",
        cancellable = false,
        neoforge = "IBucketPickupExtension.getPickupSound"
    )]
    fn bucket_pickup_sound(state: BlockState, pos: BlockPos, sound: &mut Identifier);
}
