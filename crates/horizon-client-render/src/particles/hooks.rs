//! The particle engine's mod hook points (declared in `horizon-mod-vocab/src/hooks/`): no game is
//! at hand inside the engine, so each calls its dispatch directly, with no host.
use super::{Particle, ParticleOptions, ParticleType};
use mod_api::HookId;

/// Hook point for native mods (`particle_created`, vanilla's `ParticleEngine.createParticle`):
/// the particle `particle` was made at `position` with `velocity`; `color` and `size` start as
/// its own.
#[inline(never)]
pub fn native_particle_created(
    particle: &str,
    position: [f64; 3],
    velocity: [f64; 3],
    color: &mut [f32; 4],
    size: &mut f32,
    cancel: &mut bool,
) {
    mod_api::dispatch_particle_created(particle, position, velocity, color, size, cancel);
}

/// Hook point for native mods (`rain_particle`, vanilla's
/// `WeatherEffectRenderer.tickRainParticles`): the weather is about to spawn `particle` at
/// `position`.
#[inline(never)]
pub fn native_rain_particle(particle: &mut String, position: [f64; 3], cancel: &mut bool) {
    mod_api::dispatch_rain_particle(particle, position, cancel);
}

/// The registry id a particle of `options` has: a mod type's own name, else `minecraft:<type>`.
pub(super) fn particle_id(options: &ParticleOptions) -> std::borrow::Cow<'static, str> {
    match &options.mod_particle {
        Some(name) => name.clone(),
        None => format!("minecraft:{}", options.ty.name()).into(),
    }
}

/// The mods' `particle_created` for `particle`, just made of `options`: false when one cancelled it.
pub(super) fn particle_created(
    options: &ParticleOptions,
    position: [f64; 3],
    velocity: [f64; 3],
    particle: &mut Particle,
) -> bool {
    if !mod_api::__private::listened(HookId::ParticleCreated) {
        return true;
    }
    let mut cancel = false;
    native_particle_created(
        &particle_id(options),
        position,
        velocity,
        &mut particle.rgba,
        &mut particle.size,
        &mut cancel,
    );
    !cancel
}

/// The rain's `options` at `position` after the mods' `rain_particle`: the particle a mod named
/// instead (a vanilla type with its default options, else a mod's own type), or None when one
/// cancelled it.
pub fn rain_particle(options: ParticleOptions, position: [f64; 3]) -> Option<ParticleOptions> {
    if !mod_api::__private::listened(HookId::RainParticle) {
        return Some(options);
    }
    let original = particle_id(&options);
    let mut particle = original.to_string();
    let mut cancel = false;
    native_rain_particle(&mut particle, position, &mut cancel);
    if cancel {
        return None;
    }
    if particle == original {
        return Some(options);
    }
    let vanilla = particle
        .strip_prefix("minecraft:")
        .and_then(ParticleType::from_name);
    Some(match vanilla {
        Some(ty) => ParticleOptions::simple(ty),
        None => ParticleOptions::named(particle),
    })
}
