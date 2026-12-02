//! The `is_burning` hook and helpers: declarations the mod API generator reads (see `hooks/mod.rs`).

pub trait Hooks {
    /// Whether a block state this part is attached to sets an entity on fire while the entity's box touches it (`IBlockExtension.isBurning`: fire and soul fire behave so). `entity` is the toucher's id, `pos` the block and `state` its state. `burning` starts with vanilla's answer, whether the block is a fire or soul fire block, and a part may set either value: `true` burns the entity as fire does (the ignition and the `in_fire` damage), `false` makes a fire block harmless. Asked wherever the game decides what a player's or a mob's box touches each tick; dropped items, projectiles and vehicles read vanilla's answer, and lava is decided by the fluid, not here. It fires on both sides and on the client's replayed ticks, so register the mod on both and keep the listener a pure function of its inputs. It is given the loop `context` of the side that ticks the entity, and takes no `Host`. With no part attached to the state, the owning game checks the hook subscription and prepared API block key before any event conversion, so the cost is one table lookup. Diverges from upstream: new hook.
    #[hook(
        side = "both",
        contract = "listen",
        context = "loop",
        scope = "block",
        key = "state",
        cancellable = false,
        target = "horizon_client_lib::motion::surface::native_is_burning",
        neoforge = "IBlockExtension.isBurning"
    )]
    fn is_burning();
}
