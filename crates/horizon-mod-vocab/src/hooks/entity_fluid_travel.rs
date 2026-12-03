//! The `entity_fluid_travel` hook: declarations the mod API generator reads (see `hooks/mod.rs`).

pub trait Hooks {
    /// NeoForge's `ILivingEntityExtension.moveInFluid`: the living entity `entity` of type
    /// `kind` is about to take its in-fluid travel step in `fluid` (`minecraft:water` or
    /// `minecraft:lava`, the player's and a mob's). `input` is the travel input (the
    /// strafe, vertical and forward values already scaled by the entity's speed), `velocity` the
    /// entity's velocity. Set `after_drag` (arrives `None`) to take the step over: the entity then
    /// moves by `velocity` as the part leaves it, and its velocity after the move is multiplied by
    /// the factors in `after_drag` (`[1, 1, 1]` keeps it) in place of vanilla's acceleration, drag,
    /// falling adjustment, extra gravity and ledge hop. The player's ridden-float nudge still runs. The global
    /// `living_fluid_travel` edits are skipped for a replaced step. Only the `EntityPart`s
    /// attached to the entity's type are asked; with no part the cost is one table lookup. It
    /// fires on both sides and on the client's replayed ticks, with the loop `context` and no
    /// `Host`: the answer must be a pure function of the inputs. Diverges from NeoForge: the part
    /// returns the motion instead of calling `Entity.move` itself.
    #[hook(
        side = "both",
        contract = "listen",
        context = "loop",
        scope = "entity",
        key = "kind",
        cancellable = false,
        target = "horizon_client_lib::motion::native_entity_fluid_travel",
        neoforge = "ILivingEntityExtension.moveInFluid"
    )]
    fn entity_fluid_travel();
}
