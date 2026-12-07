//! The `client_title_received` hook: declarations the mod API generator reads (see `hooks/mod.rs`).

pub trait Hooks {
    /// The server set this client's title, or its subtitle when `subtitle`
    /// is set (`ClientPacketListener.setTitleText` / `setSubtitleText`;
    /// Fabric's `ClientReceiveMessageEvents` title and subtitle events).
    /// `message` starts as the server's text; replace it and the screen shows
    /// the new one. Set `cancel` and the title stays as it was. A text the
    /// API's form cannot hold is not told. Client-side.
    #[hook(
        side = "client",
        contract = "cancel",
        out = "cancel",
        cancellable = true,
        fabric = ["ClientReceiveMessageEvents.ALLOW_TITLE", "ClientReceiveMessageEvents.MODIFY_TITLE", "ClientReceiveMessageEvents.TITLE", "ClientReceiveMessageEvents.TITLE_CANCELED", "ClientReceiveMessageEvents.ALLOW_SUBTITLE", "ClientReceiveMessageEvents.MODIFY_SUBTITLE", "ClientReceiveMessageEvents.SUBTITLE", "ClientReceiveMessageEvents.SUBTITLE_CANCELED"],
    )]
    fn client_title_received(subtitle: bool, message: &mut Text, cancel: &mut bool);
}
