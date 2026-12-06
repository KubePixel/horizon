//! The `on_remove` hook: declarations the mod API generator reads (see `hooks/mod.rs`).

pub trait Hooks {
    /// On an authoritative server, a `Level.setBlock` replaced the block `state` at `pos` with
    /// `new_state` (NeoForge's `Block.onRemove` / vanilla 26.3's `affectNeighborsAfterRemoval`
    /// moment): the block entity, if any, is already gone with its side effects, and the
    /// neighbours have not yet been told. `moved`: a piston pushed it. Heard only when the
    /// block itself changed (a property change is not a removal) and the write carried the
    /// neighbour or piston flag, as `affect_neighbors_after_removal` is. The level host writes
    /// and schedules ticks (`&mut dyn LevelWriteHost`); a write to `pos` itself is a new
    /// `setBlock` inside the old one and wins over `new_state` only if it changes the block
    /// again, so a part should write elsewhere (the lantern clearing its lights). `removed` is
    /// the mod block entity the write took from `pos` (its id, data, items and attachments as
    /// `pre_remove_side_effects` saw them), if it had one, so a removed tank controller can hand
    /// its fluid on to the parts left (`Block.onRemove` reads `BlockEntity` the same way). A
    /// panicking part is contained. With no part on the state, one table lookup per removal. Diverges from
    /// upstream: a notice, not a veto.
    #[hook(
        side = "server",
        contract = "listen",
        scope = "block",
        key = "state",
        target = "horizon_client::game::native_hooks::on_remove::GameLevel<'_>::native_on_remove",
        neoforge = "Block.onRemove"
    )]
    fn on_remove(
        dimension: LevelDimension,
        pos: BlockPos,
        state: BlockState,
        new_state: BlockState,
        moved: bool,
        removed: Option<&ModBlockEntity>,
    );
}
