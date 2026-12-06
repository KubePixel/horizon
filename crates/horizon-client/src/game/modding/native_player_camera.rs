//! `ServerPlayer.setCamera` and `getCamera` for native server mods, through a `PlayerRef`:
//! a connected player's view follows an entity the server names. The guest hub does the
//! work (`lan_player_set_camera`); this maps the handles.
use super::Game;
use mod_api::{EntityRef, PlayerRef};

impl Game<'_> {
    /// Points the connected `player`'s camera at `entity` (None: back to the player). False
    /// for a stale or connectionless player, a stale target or one the camera cannot follow.
    pub(super) fn player_set_camera(
        &mut self,
        player: PlayerRef,
        entity: Option<EntityRef>,
    ) -> bool {
        let Ok(conn) = self.player_connection(player) else {
            return false;
        };
        let camera = match entity {
            Some(entity) => {
                if entity.epoch() != player.entity().epoch()
                    || self.native_entity_target(entity).is_none()
                {
                    return false;
                }
                Some(entity.id() as i32)
            }
            None => None,
        };
        self.lan_player_set_camera(conn, camera)
    }

    /// `ServerPlayer.getCamera`: the camera's entity, the player itself without one.
    pub(super) fn player_camera_entity(&self, player: PlayerRef) -> Option<EntityRef> {
        let conn = self.player_connection(player).ok()?;
        Some(match self.lan_player_camera(conn) {
            Some(id) => EntityRef::new(player.entity().epoch(), id as u32),
            None => player.entity(),
        })
    }
}
