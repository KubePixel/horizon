//! Client block break sound.
pub trait Hooks {
    /// Asked before the sound of a block breaking (level event 2001: a player's break, another
    /// player's, the client's predicted break). Play the block's own sound through the client
    /// host and return Flow::Cancel to keep vanilla's out; otherwise vanilla plays the state's
    /// break sound at its centre, at (volume + 1) / 2 and pitch * 0.8. Not asked for air.
    #[hook(
        side = "client",
        contract = "cancel",
        out = "cancel",
        scope = "block",
        key = "state",
        neoforge = "IClientBlockExtensions.playBreakSound"
    )]
    fn play_break_sound(state: BlockState, pos: BlockPos, cancel: &mut bool);
}
