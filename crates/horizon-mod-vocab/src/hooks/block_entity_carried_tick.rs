//! A block entity's tick while a moving structure carries it.

pub trait Hooks {
    /// A server tick of a block entity of type `id` that a moving structure carries, in the
    /// structure's local cell `local` of `structure`: read and change its saved compound `nbt`,
    /// which the structure keeps and saves with the world. It runs once a game tick for each
    /// carried cell of your type, and only while the structure is resident (every chunk it covers
    /// loaded); a dormant structure's cells don't tick. The block entity is not in the world:
    /// world reads at `local` read whatever is there, not this block entity.
    #[notes = "`block_entity_carried_tick` is how a block entity keeps working inside a moving structure (`level.assemble_structure`): a carried cell has no world position, so it gets its own tick with the structure, its local cell and its saved compound. Only block entities whose type has a Part for this hook may be carried while they tick; the rest refuse assembly. Its counterpart is Create's contraption actors (`MovementBehaviour.tick`), not a NeoForge hook."]
    #[hook(
        side = "server",
        contract = "listen",
        scope = "block_entity",
        key = "id",
        neoforge = "none (Create contraptions: MovementBehaviour.tick)"
    )]
    fn block_entity_carried_tick(
        id: BlockEntityTypeKey,
        structure: StructureRef,
        local: [i32; 3],
        nbt: &mut Compound,
    );
}
