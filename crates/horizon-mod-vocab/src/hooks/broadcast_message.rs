//! The `broadcast_message` hook: declarations the mod API generator reads (see `hooks/mod.rs`).
// catalog-order: 0185

pub trait Hooks {
    /// A system line for every player (`PlayerList.broadcastSystemMessage`) is
    /// about to be logged and sent: a mod's `Messages::broadcast`, a player's
    /// join and leave lines, a death message every team may see, an
    /// advancement announcement and `/random roll`. Change `line` or set
    /// `cancel` to drop it (a death screen keeps the original message).
    #[hook(
        side = "server",
        contract = "cancel",
        out = "cancel",
        host = "read",
        neoforge = "none (NeoForge has no such event; Bukkit's BroadcastMessageEvent)",
        cancellable = true,
        fabric = ["ServerMessageEvents.ALLOW_GAME_MESSAGE", "ServerMessageEvents.GAME_MESSAGE"],
    )]
    fn broadcast_message();
}
