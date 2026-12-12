//! The `mob_effect_colors` hook: declarations the mod API generator reads (see `hooks/mod.rs`).

pub trait Hooks {
    /// New colours for mob effects (vanilla's `MobEffect.getColor`, the colour a Fabric mod sets on
    /// a `MobEffect` with Mixin): push `(effect id, 0xRRGGBB)`, the id as `minecraft:saturation`
    /// or a mod effect's own. The colour is the one potions, tipped arrows and effect particles
    /// mix (`PotionContents.getColor`, `MobEffect.createParticleOptions`) in this game, its own
    /// world included; a resource pack's Polytone effect colour still wins over it, and a server
    /// the client joins sends the particle colours it computes. A later push for the same effect
    /// wins. Asked once at start, on the client, before resources load.
    #[hook(
        side = "client",
        contract = "collect",
        out = "colors",
        context = "registration",
        neoforge = "none (vanilla MobEffect.getColor; NeoForge adds no event for it)"
    )]
    fn mob_effect_colors();
}
