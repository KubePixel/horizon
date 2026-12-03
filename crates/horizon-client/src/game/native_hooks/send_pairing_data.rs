use super::*;

impl Game<'_> {
    /// `IEntityExtension.sendPairingData`: `player` (`name`) started tracking `entity` (`uuid`) of
    /// type `kind`.
    #[inline(never)]
    pub(in crate::game) fn native_send_pairing_data(
        &mut self,
        kind: &str,
        player: u128,
        name: &str,
        entity: u32,
        uuid: u128,
    ) {
        self.fire_send_pairing_data(kind, player, name, entity, uuid);
    }

    /// Tells the tracked entity's type's parts a player started tracking it; nothing runs while
    /// no part listens.
    pub(in crate::game) fn part_send_pairing_data(
        &mut self,
        kind: &str,
        player: u128,
        name: &str,
        entity: u32,
        uuid: u128,
    ) {
        let hook = mod_api::HookId::SendPairingData;
        if mod_api::__private::has_part_hook(hook)
            && mod_api::__private::entity_part_hooked(hook, "send_pairing_data", kind)
        {
            self.native_send_pairing_data(kind, player, name, entity, uuid);
        }
    }
}
