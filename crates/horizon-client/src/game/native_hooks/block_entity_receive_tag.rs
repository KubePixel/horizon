//! A mod block entity takes over the merge of a synchronized tag.
use super::Game;
use mod_api::ModBlockEntity;
use horizon_core::nbt::Compound;
use mod_api::BlockEntityDataSource;
impl Game<'_> {
    /// The data the entity becomes when `tag` arrives (`onDataPacket`, `handleUpdateTag`):
    /// `data` unset keeps the engine's merge.
    pub(in crate::game) fn native_block_entity_receive_tag(
        pos: [i32; 3],
        entity: &ModBlockEntity,
        source: BlockEntityDataSource,
        tag: &Compound,
        data: &mut Option<Compound>,
    ) {
        Self::fire_block_entity_receive_tag(pos, entity, source, tag, data);
    }
}
