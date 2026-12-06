use super::*;
use horizon_world::level::LevelEvent;

impl Game<'_> {
    /// `ServerLevel.levelEvent`: the level in place is about to play event `id`; a mod
    /// moves `pos` or sets `cancel`. Server-side.
    pub(in crate::game) fn native_level_event_play(
        &mut self,
        level: mod_api::LevelRef,
        source: Option<mod_api::EntityRef>,
        id: i32,
        pos: &mut [i32; 3],
        data: i32,
        cancel: &mut bool,
    ) {
        self.fire_level_event_play(level, source, id, pos, data, cancel);
    }
}

impl Game<'_> {
    /// The events `process_level_events` is about to play, after the mods' `level_event_play`:
    /// a cancelled event is dropped and a moved one carries its new position. Everything
    /// that is not a `LevelEvent` passes untouched, as does everything on a client.
    pub(in crate::game) fn filter_level_events(
        &mut self,
        events: Vec<LevelEvent>,
    ) -> Vec<LevelEvent> {
        if !mod_api::__private::listened(mod_api::HookId::LevelEventPlay)
            || !self.is_logical_server()
            || self.native_lifecycle.epoch().is_none()
            || !events
                .iter()
                .any(|e| matches!(e, LevelEvent::LevelEvent { .. }))
        {
            return events;
        }
        let level = self.level_ref(self.lend_epoch(), self.dim.key());
        let mut kept = Vec::with_capacity(events.len());
        for event in events {
            let LevelEvent::LevelEvent {
                id,
                pos,
                data,
                source,
            } = event
            else {
                kept.push(event);
                continue;
            };
            let who = source.and_then(|s| self.player(s.0)).map(|p| p.entity());
            let mut at = [pos.x, pos.y, pos.z];
            let mut cancel = false;
            self.native_level_event_play(level, who, id, &mut at, data, &mut cancel);
            if !cancel {
                kept.push(LevelEvent::LevelEvent {
                    id,
                    pos: horizon_core::position::BlockPos::new(at[0], at[1], at[2]),
                    data,
                    source,
                });
            }
        }
        kept
    }
}
