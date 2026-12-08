//! A player chat message as its sender signed it (`PlayerChatMessage`), for
//! `client_chat_received`.
#[allow(unused_imports)]
use crate::*;

/// NeoForge's `ClientChatReceivedEvent.Player.getPlayerChatMessage()`: the
/// message as the player sent it, beside the decorated line the chat shows.
/// The signature bytes are left out; `signed` says whether one validated.
#[derive(Clone, Debug, Default, PartialEq, horizon_mod_api_macros::Wire)]
// exhaustive: the game builds it with a literal; mods only read it
pub struct PlayerChatInfo {
    /// `signedBody().content()`: the plain text the player typed.
    pub body: String,
    /// The message carries a signature that validated (`hasSignature`).
    pub signed: bool,
    /// `timeStamp()`, in milliseconds since the epoch.
    pub timestamp_ms: i64,
    /// `salt()`.
    pub salt: i64,
    /// `unsignedContent()`: the server's replacement for `body`, if it set one.
    pub unsigned_content: Option<Text>,
    /// `filterMask()`.
    pub filter: ChatFilter,
}

/// `FilterMask`: which characters of `body` the server's filter hides.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
// exhaustive: vanilla's three filter mask types
#[derive(horizon_mod_api_macros::Wire)]
pub enum ChatFilter {
    /// `PASS_THROUGH`: nothing is hidden.
    #[default]
    PassThrough,
    /// `FULLY_FILTERED`: the whole message is hidden.
    FullyFiltered,
    /// `PARTIALLY_FILTERED`: the hidden characters, as a `BitSet`'s words:
    /// bit `i % 64` of word `i / 64` (least significant bit first) hides the
    /// `i`th UTF-16 code unit of `body`.
    Partial(Vec<u64>),
}

/// Which message a mod cancelled, for `Hooks::client_message_canceled` (Fabric's
/// `ClientReceiveMessageEvents` and `ClientSendMessageEvents` `*_CANCELED`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
#[derive(horizon_mod_api_macros::Wire)]
pub enum ClientMessageCanceled {
    /// A player's chat line from the server (`client_chat_received`, not `system`).
    ReceivedChat,
    /// A system message from the server (`client_chat_received` with `system`).
    ReceivedGame,
    /// The server's title (`client_title_received`).
    Title,
    /// The server's subtitle (`client_title_received` with `subtitle`).
    Subtitle,
    /// A chat line the player was sending (`client_chat`).
    SentChat,
    /// A command the player typed, which a client mod ran instead (`command`).
    SentCommand,
}
