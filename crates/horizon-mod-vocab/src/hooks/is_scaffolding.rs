//! The `is_scaffolding` hooks and helpers: declarations the mod API generator reads (see `hooks/mod.rs`).

pub trait Hooks {
    /// Whether the block state this part is attached to is scaffolding to a climbing player (`IBlockExtension.isScaffolding`, and its `IBlockStateExtension` mirror, which `LivingEntity.handleOnClimbable` asks of the block the entity stands in before a sneaking player stops sliding down a climbable block). `entity` is the climber's id and `pos` the block it stands in; `state` is that block's state. `scaffolding` starts with vanilla's answer, whether the block is a scaffolding block (its class, so a mod block built on the scaffolding template starts true), and a part may set either value: `true` lets a sneaking climber descend the block as scaffolding does, `false` makes it grip like a ladder. Asked for the player only, each tick it climbs and sneaks downward. It fires on both sides and on the client's replayed ticks, so register the mod on both and keep the listener a pure function of its inputs. It is given the loop `context` of the side that ticks the entity, and takes no `Host`. With no part attached to the state, the owning game checks the hook subscription and prepared API block key before any event conversion, so the cost is one table lookup. Diverges from upstream: new hook.
    #[hook(
        side = "both",
        contract = "listen",
        context = "loop",
        scope = "block",
        key = "state",
        cancellable = false,
        target = "horizon_client_lib::motion::surface::native_is_scaffolding",
        neoforge = "IBlockExtension.isScaffolding"
    )]
    fn is_scaffolding();
}
