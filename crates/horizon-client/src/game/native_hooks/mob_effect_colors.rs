use super::*;

impl Game<'_> {
    /// Mob effect colours the mods replace (`MobEffect.getColor`): `(effect id, 0xRRGGBB)` each.
    /// Asked once at start, on the client.
    pub(in crate::game) fn native_mob_effect_colors(
        context: &mod_api::RegistrationContext,
        colors: &mut Vec<(String, u32)>,
    ) {
        Self::fire_mob_effect_colors(context, colors);
    }
}
