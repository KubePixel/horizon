use super::*;
pub(crate) fn resolved_effects() -> &'static OnceLock<horizon_mod_runtime::registry_keys::Effects> {
    static EMPTY: OnceLock<horizon_mod_runtime::registry_keys::Effects> = OnceLock::new();
    installed().map_or(&EMPTY, |installed| &installed.effects)
}

/// Registrar operations for effects.
pub trait EffectsRegistrar {
    /// Request an effect by canonical registry id. All mods' declarations are checked at load.
    fn effect_key(&mut self, id: &str) -> crate::EffectKey;

    /// Attach `part`, of kind `kind`, to the mob effect `effect` (`minecraft:speed`,
    /// `mymod:glow`).
    fn attach_mob_effect_part(
        &mut self,
        effect: &str,
        kind: &'static str,
        part: Arc<dyn MobEffectPart>,
    );
}

impl HookParts {
    pub(crate) fn mob_effect<'k>(
        &self,
        id: impl FnOnce() -> Option<&'k str>,
    ) -> &[Attached<dyn MobEffectPart>] {
        attached(&self.mob_effects, id)
    }
}

impl dyn Registrar + '_ {
    /// Attach `part` to the mob effect `effect` (`IClientMobEffectExtensions` registered for it by
    /// `RegisterClientExtensionsEvent.registerMobEffect`): its client methods are asked only for
    /// that effect.
    pub fn mob_effect_part<P: MobEffectPart>(&mut self, effect: &str, part: P) {
        self.attach_mob_effect_part(effect, type_name::<P>(), Arc::new(part));
    }
}
