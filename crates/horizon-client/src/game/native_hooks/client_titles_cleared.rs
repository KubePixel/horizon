use super::*;

impl Game<'_> {
    /// The server cleared the titles; `reset` also reset their fade times. Client-side.
    pub(in crate::game) fn native_client_titles_cleared(&mut self, reset: bool) {
        self.fire_client_titles_cleared(reset);
    }
}
