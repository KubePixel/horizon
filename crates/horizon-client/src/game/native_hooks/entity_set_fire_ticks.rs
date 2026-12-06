use super::*;

impl Game<'_> {
    /// `Entity.setRemainingFireTicks` raising a player's, guest's or mob's fire:
    /// a mod changes `requested` or sets `cancel` to keep `current`. Server-side.
    pub(in crate::game) fn native_entity_set_fire_ticks(
        &mut self,
        entity: mod_api::EntityRef,
        current: i32,
        requested: &mut i32,
        cancel: &mut bool,
    ) {
        self.fire_entity_set_fire_ticks(entity, current, requested, cancel);
    }
}

thread_local! {
    /// A listener that sets fire from inside `entity_set_fire_ticks` is not asked again.
    static ASKING: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

impl Game<'_> {
    /// What `entity_set_fire_ticks` leaves of a change from `current` to `requested`: None
    /// when a mod cancelled it, else the (maybe adjusted) value. Only a rise is asked, and
    /// only on a server with a listener.
    pub(in crate::game) fn allowed_fire_ticks(
        &mut self,
        entity: mod_api::EntityRef,
        current: i32,
        requested: i32,
    ) -> Option<i32> {
        if requested <= current
            || !mod_api::__private::listened(mod_api::HookId::EntitySetFireTicks)
            || !self.is_logical_server()
            || ASKING.replace(true)
        {
            return Some(requested);
        }
        let (mut asked, mut cancel) = (requested, false);
        self.native_entity_set_fire_ticks(entity, current, &mut asked, &mut cancel);
        ASKING.set(false);
        (!cancel).then_some(asked)
    }

    /// The mobs' fire ticks before a tick, when a mod listens to `entity_set_fire_ticks`.
    pub(in crate::game) fn fire_watch(&self) -> Vec<(u32, i32)> {
        if !mod_api::__private::listened(mod_api::HookId::EntitySetFireTicks)
            || !self.is_logical_server()
        {
            return Vec::new();
        }
        self.mobs.iter().map(|m| (m.id, m.fire_ticks)).collect()
    }

    /// Asks `entity_set_fire_ticks` for each mob whose fire rose since `fire_watch` (an
    /// ignition: sun, lava, fire, a burning arrow, lightning, fire aspect), and gives it
    /// back what the mods left of the change.
    pub(in crate::game) fn fire_settle(&mut self, watched: Vec<(u32, i32)>) {
        let Some(epoch) = self.native_lifecycle.epoch() else {
            return;
        };
        for (id, before) in watched {
            let Some(now) = self.mobs.iter().find(|m| m.id == id).map(|m| m.fire_ticks) else {
                continue;
            };
            if now <= before {
                continue;
            }
            let allowed = self
                .allowed_fire_ticks(mod_api::EntityRef::new(epoch, id), before, now)
                .unwrap_or(before);
            if allowed != now
                && let Some(m) = self.mobs.iter_mut().find(|m| m.id == id)
            {
                m.fire_ticks = allowed;
                m.needs_sync = true;
            }
        }
    }
}
