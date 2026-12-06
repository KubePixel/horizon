use super::*;

impl Game<'_> {
    /// `ClientAdvancements.update` at its end: the advancements the update added, gave progress
    /// to and removed. Client-side.
    pub(in crate::game) fn native_client_advancements_updated(
        &self,
        added: &[mod_api::Identifier],
        progressed: &[mod_api::Identifier],
        removed: &[mod_api::Identifier],
    ) {
        self.fire_client_advancements_updated(added, progressed, removed);
    }
}
