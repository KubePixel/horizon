//! The `rain_particle` hook: declarations the mod API generator reads (see `hooks/mod.rs`).

pub trait Hooks {
    /// The weather is about to spawn one rain splash at `position` (vanilla's
    /// `WeatherEffectRenderer.tickRainParticles`, in 26.3 `ClientLevel.tickWeatherEffects`, which
    /// Fabric mods such as Cool Rain, Particular and Subtle Effects patch with Mixin): `particle`
    /// is `minecraft:rain`, or `minecraft:smoke` over lava, a magma block or a lit campfire.
    /// Replace `particle` with another id to spawn that instead (a vanilla type gets its default
    /// options, any other id is a mod's own registered type), or cancel (return `Flow::Cancel`) and
    /// nothing spawns there. Asked for each splash of each client tick while it rains around the
    /// camera, after the spot was picked, so neither changes which spots rain or the rain sound. It
    /// runs inside the weather tick with no `Host`: keep it cheap. Client-side.
    #[hook(
        side = "client",
        contract = "cancel",
        out = "cancel",
        target = "horizon_client_render::particles::hooks::native_rain_particle",
        neoforge = "none (vanilla WeatherEffectRenderer.tickRainParticles; NeoForge adds no event for it)"
    )]
    fn rain_particle();
}
