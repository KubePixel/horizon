use super::*;

/// The hook points. Each does nothing in Horizon.
impl Game<'_> {
    /// A player swung at a block a moving structure carries. Server-side.
    #[inline(never)]
    pub(in crate::game) fn native_structure_block_attack(
        &mut self,
        player: u128,
        structure: mod_api::StructureRef,
        local: [i32; 3],
        face: mod_api::BlockFace,
        location: [f64; 3],
    ) {
        self.fire_structure_block_attack(player, structure, local, face, location);
    }
}
