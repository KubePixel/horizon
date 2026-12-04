//! The `entity_inside_after` hook: declarations the mod API generator reads (see `hooks/mod.rs`).

pub trait Hooks {
    /// An entity's block sweep crossed a block state this part is attached to (the moment
    /// `Block.entityInside` runs), told again once the entity's batch has ticked, with a
    /// `&mut dyn ServerHost` and the entity's `EntityRef` (`event.entity`): what `entity_inside`
    /// cannot do, because it runs mid-move on a read-only host with queued writes. Use it to
    /// take an item entity onto a belt, feed a funnel, or merge into a block entity's data;
    /// the entity can be moved, pushed, read or removed through its handle like any other
    /// (`entity_move`, `entity_push`, the `item_entity_*` methods). `event.precise` is
    /// `Entity.checkInsideBlocks`' flag. Fires for players, mobs, items and projectiles, once
    /// per contact the sweep made, in the order they happened; a contact whose entity is gone,
    /// or whose block is no longer the state it touched, is dropped. Only a state a part
    /// listens for is recorded: with no such part a contact costs one `block_listens` test.
    /// Beyond NeoForge; Diverges from upstream: new hook.
    #[hook(
        side = "server",
        contract = "listen",
        scope = "block",
        key = "state",
        neoforge = "none (vanilla Block.entityInside; NeoForge adds no event or extension for it)"
    )]
    fn entity_inside_after();
}
