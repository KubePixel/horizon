use super::*;

impl Game<'_> {
    /// `block_entity_carried_tick`: one carried cell's tick, fired by the structures' tick
    /// (carrier_transfers.rs) for each resident structure's cells whose type has a Part for it.
    pub(in crate::game) fn native_block_entity_carried_tick(
        &mut self,
        call: mod_api::__private::BlockEntityCarriedTickCall<'_>,
    ) {
        self.fire_block_entity_carried_tick(call);
    }
}
