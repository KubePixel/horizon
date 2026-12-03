//! The `collision_extends_vertically` hook: declarations the mod API generator reads (see `hooks/mod.rs`).

pub trait Hooks {
    /// Whether the block state this part is attached to counts as reaching above its own cell
    /// to an entity standing on it (`IBlockExtension.collisionExtendsVertically`, which
    /// `Entity.getOnPos` asks of the block an entity is supported by): set `extends` to decide.
    /// `pos` is that block and `state` its state. `extends` starts with vanilla's answer: a
    /// block in `#minecraft:fences` when the entity's offset below its feet is at most half a
    /// block, a block in `#minecraft:walls`, or a fence gate. `true` makes the entity's block
    /// position (the one its steps, landings, friction and sounds read) that block, as a fence's
    /// is; `false` refuses it though a tag lists it. The entity is not passed (the engine's
    /// support lookup is made from the entity's position alone), so answer from the state and
    /// position. Read for the player and every mob, on both sides and on the client's replayed
    /// ticks, so register the mod on both and keep the listener a pure function of its inputs. It
    /// is given the loop `context` of the side that ticks the entity, and takes no `Host`. With no
    /// part attached to the state, the owning game checks the hook subscription and prepared API
    /// block key before any event conversion, so the cost is one table lookup. Diverges from
    /// upstream: the entity is not an argument.
    #[hook(
        side = "both",
        contract = "listen",
        context = "loop",
        scope = "block",
        key = "state",
        cancellable = false,
        target = "horizon_client_lib::motion::surface::native_collision_extends_vertically",
        neoforge = "IBlockExtension.collisionExtendsVertically"
    )]
    fn collision_extends_vertically();
}
