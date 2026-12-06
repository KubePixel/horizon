//! The `mouse_look_delta` hook: declarations the mod API generator reads (see `hooks/mod.rs`).

pub trait Hooks {
    /// The raw mouse movement a grabbed player's view is about to turn by this frame
    /// (`MouseHandler.accumulatedDX` and `accumulatedDY`, in pixels, before sensitivity, the
    /// cinematic camera and inversion), once a frame, before `calculate_player_turn`'s options
    /// are applied. Not asked when the pointer is not grabbed, the window is not focused, or
    /// the mouse did not move. Set `cancel` to swallow the movement: the view does not turn
    /// by it (Supplementaries' cannon aiming) and the movement is spent, not kept for later.
    /// A controller's look is not mouse movement and is not told.
    #[hook(
        side = "client",
        contract = "listen",
        neoforge = "none (MouseHandler.turnPlayer fires no event; CalculatePlayerTurnEvent only changes the options)",
        cancellable = false
    )]
    fn mouse_look_delta();
}
