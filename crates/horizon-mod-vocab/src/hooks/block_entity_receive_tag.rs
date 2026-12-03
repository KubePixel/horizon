//! The `block_entity_receive_tag` hook: declarations the mod API generator reads (see `hooks/mod.rs`).

pub trait Hooks {
    /// A synchronized `tag` arrived for this client's copy of the mod block entity at `pos`
    /// (`IBlockEntityExtension.onDataPacket` for an update packet, `handleUpdateTag` for a
    /// chunk's), before the engine merges it: `entity` holds the data as it is now. Set `data`
    /// to the data the entity becomes (a merge of your own, a replacement, or `entity`'s own
    /// data to ignore the tag); leave it unset for the engine's merge. Asked once for each
    /// accepted tag, with the same gates as `block_entity_data_received`, which is told
    /// afterwards with the data that resulted.
    #[hook(
        side = "client",
        contract = "replace",
        out = "data",
        scope = "block_entity",
        key = "entity",
        neoforge = "IBlockEntityExtension.onDataPacket, IBlockEntityExtension.handleUpdateTag"
    )]
    fn block_entity_receive_tag();
}
