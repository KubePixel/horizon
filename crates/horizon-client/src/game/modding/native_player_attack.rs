//! A player's attack strength for native server mods, through a `PlayerRef`:
//! `Player.getAttackStrengthScale(partial)`, the charge `Player.attack` reads
//! at its start (`attack_entity` fires before that, and before the swing
//! resets the ticker). Reads return None for a stale handle or a player who
//! isn't online here; a resting guest reads its saved body.
use super::Game;
use super::native_server::PlayerRead;
use horizon_client::attack_strength::{BASE_ATTACK_SPEED, delay};
use mod_api::PlayerRef;

impl Game<'_> {
    /// Sets `Player.attackStrengthTicker` for the player `living` names.
    pub(in crate::game) fn living_set_attack_strength_ticker(
        &mut self,
        living: mod_api::LivingRef,
        ticks: i32,
    ) -> bool {
        let Some(target) = self.native_living_target(living) else {
            return false;
        };
        self.for_player(target, |game| game.attack_ticks = ticks.max(0) as u32)
            .is_some()
    }

    /// `Player.getAttackStrengthScale(partial)` for `player`.
    /// Returns `None` for a non-finite partial tick; finite partials are not restricted.
    pub(in crate::game) fn player_attack_strength_scale(
        &self,
        player: PlayerRef,
        partial: f32,
    ) -> Option<f32> {
        if !partial.is_finite() {
            return None;
        }
        let read = self.player_handle_read(player)?;
        // 1.8.9 had no attack cooldown.
        if self.legacy_rules() {
            return Some(1.0);
        }
        Some(match read {
            PlayerRead::Acting { .. } => return self.attack_strength_scale_at(partial),
            PlayerRead::Guest(guest) => {
                let (ticks, item) = self
                    .lan
                    .as_ref()?
                    .play
                    .get(&guest.conn)
                    .map_or((0, None), |play| (play.attack_ticks(), play.attack_item()));
                let speed = guest_attack_speed(self, guest, item);
                ((ticks as f32 + partial) / delay(speed)).clamp(0.0, 1.0)
            }
        })
    }
}

/// `Game.main_hand_attack_speed` for a guest between turns: its saved body's
/// attack speed base, the main-hand item of its last tick, and its effects'
/// modifiers.
fn guest_attack_speed(
    game: &Game<'_>,
    guest: &horizon_client::lan::guest::Guest,
    item: Option<&str>,
) -> f64 {
    let base = guest
        .motion
        .as_ref()
        .and_then(|player| {
            let key = player.attributes.key("minecraft:attack_speed")?;
            let handle = player.attributes.lookup(Some(&key))?;
            player
                .attributes
                .instance(&handle)
                .ok()
                .map(|value| value.base_value())
        })
        .unwrap_or(BASE_ATTACK_SPEED);
    let value = base
        + item
            .and_then(|id| game.items().get(id))
            .map_or(0.0, |info| f64::from(info.attack_speed));
    game.sanitize_attack_speed(
        guest
            .effects
            .modifiers()
            .into_iter()
            .filter(|modifier| modifier.0 == "minecraft:attack_speed")
            .fold(value, |value, modifier| value * (1.0 + modifier.2)),
    )
}

#[cfg(test)]
mod tests {
    use horizon_client::motion::PlayerMotion;
    use horizon_core::geometry::Vec3;

    /// A mod writes a player's attack strength ticker: a refill, a reset, a negative count
    /// as 0, and a mob has none.
    #[test]
    #[ignore = "daily"]
    fn a_mod_writes_a_players_attack_strength_ticker() {
        super::super::native_entity_refs::tests::with_game(|game| {
            game.player = Some(PlayerMotion::new(game.motion, Vec3::ZERO).unwrap());
            crate::game::native_entity_refs::tests::bind_local_player(game, 20, 123);
            let living = game.living(game.entity(20).unwrap()).unwrap();
            assert!(living.set_attack_strength_ticker(game, 7));
            assert_eq!(game.attack_ticks, 7);
            assert!(living.set_attack_strength_ticker(game, -3));
            assert_eq!(game.attack_ticks, 0);
            let kind = game
                .res
                .mob_types()
                .get("minecraft:zombie")
                .unwrap()
                .clone();
            game.mobs
                .push(horizon_client::mobs::Mob::new(21, kind, Vec3::ZERO, 0.0));
            let mob = game.living(game.entity(21).unwrap()).unwrap();
            assert!(!mob.set_attack_strength_ticker(game, 5));
            assert_eq!(game.attack_ticks, 0);
        });
    }
}
