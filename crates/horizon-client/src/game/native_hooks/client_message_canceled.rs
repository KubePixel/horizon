use super::*;

impl Game<'_> {
    /// A mod cancelled the message `message` of kind `kind`; every mod is told. Client-side.
    pub(in crate::game) fn native_client_message_canceled(
        &mut self,
        kind: mod_api::ClientMessageCanceled,
        message: &mod_api::Text,
    ) {
        self.fire_client_message_canceled(kind, message);
    }

    /// `native_client_message_canceled` when a mod listens.
    pub(in crate::game) fn message_canceled(
        &mut self,
        kind: mod_api::ClientMessageCanceled,
        message: &mod_api::Text,
    ) {
        if mod_api::__private::listened(mod_api::HookId::ClientMessageCanceled) {
            self.native_client_message_canceled(kind, message);
        }
    }
}
