//! The `client_message_canceled` hook: declarations the mod API generator reads (see `hooks/mod.rs`).

pub trait Hooks {
    /// A mod cancelled a message (`kind`): a chat line or system message from the server
    /// (`client_chat_received`), a title or subtitle (`client_title_received`), a chat line the
    /// player was sending (`client_chat`) or a command a client mod ran (`command`). Told to
    /// every mod, the cancelling one included, after the message was dropped. `message` is the
    /// message as the listeners left it; a sent chat line or command is its literal text, the
    /// command without its slash. Client-side.
    #[hook(
        side = "client",
        contract = "listen",
        cancellable = false,
        fabric = ["ClientReceiveMessageEvents.CHAT_CANCELED", "ClientReceiveMessageEvents.GAME_CANCELED", "ClientReceiveMessageEvents.TITLE_CANCELED", "ClientReceiveMessageEvents.SUBTITLE_CANCELED", "ClientSendMessageEvents.CHAT_CANCELED", "ClientSendMessageEvents.COMMAND_CANCELED"],
    )]
    fn client_message_canceled();
}
