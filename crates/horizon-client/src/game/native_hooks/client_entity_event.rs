use super::*;

impl Game<'_> {
    /// The client is about to handle entity event `event` of `entity`, of type `kind`
    /// (`Entity.handleEntityEvent`); set `cancel` and it plays nothing for it. Client-side.
    pub(in crate::game) fn native_client_entity_event(
        &mut self,
        entity: u32,
        kind: &str,
        event: i8,
        cancel: &mut bool,
    ) {
        self.fire_client_entity_event(entity, kind, event, cancel);
    }

    /// Whether a mod canceled the client's handling of entity event `event` of entity `id` of type
    /// `kind` (looked up when None); false at once while no mod listens, or for an entity the
    /// client does not know.
    pub(in crate::game) fn client_entity_event_canceled(
        &mut self,
        id: i32,
        kind: Option<&str>,
        event: i8,
    ) -> bool {
        if !mod_api::__private::listened(mod_api::HookId::ClientEntityEvent) {
            return false;
        }
        let Some(kind) = kind
            .map(str::to_owned)
            .or_else(|| self.client_event_entity_kind(id))
        else {
            return false;
        };
        let mut cancel = false;
        self.native_client_entity_event(id as u32, &kind, event, &mut cancel);
        cancel
    }

    /// The type of entity `id` as this client knows it: on a server's client its own player or a
    /// tracked entity, in a world the window runs a mob, another entity or a projectile.
    fn client_event_entity_kind(&self, id: i32) -> Option<String> {
        if let Some(r) = &self.remote {
            if r.entity_id == id {
                return Some("minecraft:player".to_owned());
            }
            return r.tracked_entity(id).map(|(kind, _)| kind.to_owned());
        }
        let id = u32::try_from(id).ok()?;
        self.rider_part_kind(id).or_else(|| {
            self.creatures
                .projectiles
                .iter()
                .find(|p| p.id == id)
                .map(|p| p.entity_type().to_owned())
        })
    }
}
