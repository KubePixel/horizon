//! The `effect_sort_order` hook: declarations the mod API generator reads (see `hooks/mod.rs`).

pub trait Hooks {
    /// The order the HUD and the inventory list an active effect in (`IMobEffectExtension.getSortOrder`,
    /// asked of the effect with its `MobEffectInstance`): `effect` is its id (`minecraft:speed`,
    /// `<mod>:<path>`), `amplifier`, `duration` (-1 for infinite) and `ambient` the instance's, and
    /// `sort_order` starts with the effect's own value, its colour unless a content mod declared a
    /// `sort_order`. Set it and the effect sorts there, where vanilla compares the colour. Asked
    /// each frame the HUD or the inventory panels list the effect, for every effect, so a mod
    /// ignores effects it does not own and answers from the arguments alone. Client-side. With no
    /// listener nothing is asked. Diverges from upstream: a global hook, not a method on the effect.
    #[hook(
        side = "client",
        contract = "listen",
        neoforge = "IMobEffectExtension.getSortOrder",
        cancellable = false
    )]
    fn effect_sort_order(
        effect: &str,
        amplifier: i32,
        duration: i32,
        ambient: bool,
        sort_order: &mut i32,
    );
}
