//! The `structure_block_use` hook: declarations the mod API generator reads (see `hooks/mod.rs`).

pub trait Hooks {
    /// A player used (right-clicked) a block a moving structure carries: their view ray, from
    /// their eyes within their block reach, met the block of `structure` in its local cell
    /// `local` on face `face` at `location` (world space), nearer than any world block they
    /// aimed at. `player` is the player's UUID and `hand` `mainhand` or `offhand`. The click is
    /// spent on the structure: no item is used and no world block is used or placed, and the
    /// player's client is corrected. A mod opens the carried block's menu, edits its data
    /// (`level.set_structure_cell_data`) or ignores it. Asked on the server, for every player
    /// (the server reads the ray itself, so a vanilla client works too). Diverges from upstream:
    /// new hook (Create's contraption interactions).
    #[hook(
        side = "server",
        contract = "listen",
        neoforge = "none (Create contraptions: ContraptionInteractionPacket)",
        cancellable = false
    )]
    fn structure_block_use();
}
