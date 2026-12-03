use super::*;

impl Game<'_> {
    /// The key a session value is stored under: the running mod's id and `key`.
    fn session_key(key: &str) -> Option<(String, String)> {
        let id = mod_api::content::crash::current_native_mod()?;
        Some((id.to_owned(), key.to_owned()))
    }

    pub(in crate::game) fn client_session_set(&mut self, key: &str, value: Vec<u8>) -> bool {
        let Some(key) = Self::session_key(key) else {
            return false;
        };
        self.client_session_data.insert(key, value);
        true
    }

    pub(in crate::game) fn client_session_get(&self, key: &str) -> Option<Vec<u8>> {
        self.client_session_data
            .get(&Self::session_key(key)?)
            .cloned()
    }

    pub(in crate::game) fn client_session_remove(&mut self, key: &str) -> bool {
        Self::session_key(key).is_some_and(|k| self.client_session_data.remove(&k).is_some())
    }
}
