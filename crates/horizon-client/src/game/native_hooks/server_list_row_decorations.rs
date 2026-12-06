use super::*;
use crate::game::{api_values::TryIntoEngine, host::draw::GameDrawContext};
use horizon_client::multiplayer::SavedServerRow;

impl Game<'_> {
    pub(in crate::game) fn native_server_list_row_decorations(
        &self,
        call: mod_api::__private::ServerListRowDecorationsCall<'_>,
    ) {
        self.fire_server_list_row_decorations(call);
    }

    /// A ping's answer as a mod sees it; None when its description cannot cross the text boundary.
    pub(in crate::game) fn server_list_status(
        &self,
        record: horizon_client::multiplayer::StatusRecord,
    ) -> Option<mod_api::ServerListStatus> {
        use crate::game::api_values::TryIntoApi;
        Some(mod_api::ServerListStatus {
            motd: record.motd.try_into_api().ok()?,
            version: record.version,
            protocol: record.protocol,
            players: record.players,
            ping_ms: record.ping_ms,
            extra: record.extra,
        })
    }
    /// Tells `server_status_received` each answer that arrived since the last frame.
    pub(in crate::game) fn tell_server_statuses(&self) {
        if !mod_api::__private::listened(mod_api::HookId::ServerStatusReceived) {
            return;
        }
        for (address, record) in horizon_client::multiplayer::take_fresh_statuses() {
            if let Some(status) = self.server_list_status(record) {
                self.native_server_status_received(&address, &status);
            }
        }
    }

    pub(in crate::game) fn decorate_server_row(
        &self,
        row: SavedServerRow<'_>,
        batch: &mut HudBatch,
    ) -> Vec<horizon_client::text::Text> {
        let first = batch.vertices.len();
        let mut tooltip = Vec::new();
        let status = horizon_client::multiplayer::status_of(&row.server.ip)
            .and_then(|record| self.server_list_status(record));
        {
            let mut draw = GameDrawContext::new(self, batch);
            self.native_server_list_row_decorations(
                mod_api::__private::ServerListRowDecorationsCall {
                    name: &row.server.name,
                    address: &row.server.ip,
                    rect: row.rect,
                    visible_rect: row.visible_rect,
                    mouse: row.mouse,
                    status: status.as_ref(),
                    draw: &mut draw,
                    tooltip: &mut tooltip,
                },
            );
        }
        if batch.vertices.len() > first {
            let [x, y, w, h] = row.visible_rect;
            batch.clip_since(first, x, y, x + w, y + h);
        }
        if row.mouse.is_some() {
            tooltip.try_into_engine(&()).unwrap_or_default()
        } else {
            Vec::new()
        }
    }
}
