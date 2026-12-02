//! Mod-owned world fluid registration values.
/// Simulation and bucket settings for a declared world fluid.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
#[derive(horizon_mod_api_macros::Wire)]
pub struct WorldFluid {
    /// Ticks between flow steps, at least one.
    pub tick_delay: i32,
    /// Amount lost per block, from one to seven.
    pub drop_off: i32,
    /// Search distance for a way down, from one to four.
    pub slope_find_distance: i32,
    /// Whether two sources can create another source.
    pub source_conversion: bool,
    /// Whether a filled bucket is registered.
    pub bucket: bool,
    /// How much it resists a blast (`IFluidExtension.getExplosionResistance`), 0 or more;
    /// water's 100 by default.
    pub explosion_resistance: f32,
    /// Sound event id its bucket plays when it fills; none keeps water's.
    pub bucket_fill_sound: Option<String>,
    /// Sound event id its bucket plays when it empties; none keeps water's.
    pub bucket_empty_sound: Option<String>,
    /// The light its block gives off (`FluidType.Properties.lightLevel`), 0 to 15; none by default.
    pub light_level: u8,
    /// Its density (`FluidType.Properties.density`), as kilograms per cubic metre; water's 1000. A negative one is a gas. Read by mods; the game's own motion does not use it.
    pub density: i32,
    /// Its temperature (`FluidType.Properties.temperature`), in kelvin; water's 300. Read by mods only.
    pub temperature: i32,
    /// Its viscosity (`FluidType.Properties.viscosity`); water's 1000. Read by mods only.
    pub viscosity: i32,
    /// How hard its current pushes an entity per tick (`FluidType.Properties.motionScale`); water's 0.014. Used when `can_push_entity` is on.
    pub motion_scale: f64,
    /// What an entity's fall distance is multiplied by each tick in it (`fallDistanceModifier`): 0 resets a fall as water does, 0.5 halves it as lava does, 1 (the default) leaves it.
    pub fall_distance_modifier: f32,
    /// Whether its current moves entities (`canPushEntity`). Off by default.
    pub can_push_entity: bool,
    /// Whether an entity swims in it (`canSwim`). Off by default.
    pub can_swim: bool,
    /// Whether an entity's air runs out with its eyes in it (`canDrown`). Off by default.
    pub can_drown: bool,
    /// Whether it puts out a burning entity and fire beside it (`canExtinguish`). Off by default.
    pub can_extinguish: bool,
    /// Whether it keeps farmland wet (`canHydrate`). Off by default.
    pub can_hydrate: bool,
    /// Whether a boat floats on it (`supportsBoating`). Off by default.
    pub supports_boating: bool,
    /// The sound event an entity swimming in it plays (`SoundActions.FLUID_SWIM`), a namespaced id; none keeps vanilla swim sound.
    pub swim_sound: Option<String>,
    /// The sound event an entity entering it plays (`SoundActions.FLUID_SPLASH`), a namespaced id; none plays none.
    pub splash_sound: Option<String>,
    /// How pathfinding sees its blocks (`IFluidExtension.getBlockPathType`): `blocked`, `open`, `walkable`, `water`, `lava`, `damaging`, `fire` or `damage_cautious`; none keeps the block's own.
    pub path_type: Option<String>,
}
impl Default for WorldFluid {
    fn default() -> Self {
        Self {
            tick_delay: 5,
            drop_off: 1,
            slope_find_distance: 4,
            source_conversion: false,
            bucket: true,
            explosion_resistance: 100.0,
            bucket_fill_sound: None,
            bucket_empty_sound: None,
            light_level: 0,
            density: 1000,
            temperature: 300,
            viscosity: 1000,
            motion_scale: 0.014,
            fall_distance_modifier: 1.0,
            can_push_entity: false,
            can_swim: false,
            can_drown: false,
            can_extinguish: false,
            can_hydrate: false,
            supports_boating: false,
            swim_sound: None,
            splash_sound: None,
            path_type: None,
        }
    }
}

impl WorldFluid {
    /// Refuses values the simulation cannot run: no step, no spread, or an unbounded search.
    pub fn check(&self) -> Result<(), String> {
        if self.tick_delay < 1 {
            return Err("tick_delay is 1 or more".into());
        }
        if !(1..=7).contains(&self.drop_off) {
            return Err("drop_off is 1 to 7".into());
        }
        if !(1..=4).contains(&self.slope_find_distance) {
            return Err("slope_find_distance is 1 to 4".into());
        }
        if !self.explosion_resistance.is_finite() || self.explosion_resistance < 0.0 {
            return Err("explosion_resistance is 0 or more".into());
        }
        if self.light_level > 15 {
            return Err("light_level is 0 to 15".into());
        }
        if !self.motion_scale.is_finite() || self.motion_scale < 0.0 {
            return Err("motion_scale is 0 or more".into());
        }
        if !self.fall_distance_modifier.is_finite() || self.fall_distance_modifier < 0.0 {
            return Err("fall_distance_modifier is 0 or more".into());
        }
        for (key, sound) in [
            ("bucket_fill_sound", &self.bucket_fill_sound),
            ("bucket_empty_sound", &self.bucket_empty_sound),
            ("swim_sound", &self.swim_sound),
            ("splash_sound", &self.splash_sound),
        ] {
            if let Some(id) = sound {
                let ok = |b: u8| b.is_ascii_lowercase() || b.is_ascii_digit() || b"_.-".contains(&b);
                let valid = id.split_once(':').is_some_and(|(ns, path)| {
                    !ns.is_empty()
                        && !path.is_empty()
                        && ns.bytes().all(ok)
                        && path.bytes().all(|b| ok(b) || b == b'/')
                });
                if !valid {
                    return Err(format!("{key} is a namespaced sound event id"));
                }
            }
        }
        const PATH_TYPES: [&str; 8] = [
            "blocked", "open", "walkable", "water", "lava", "damaging", "fire", "damage_cautious",
        ];
        if self.path_type.as_deref().is_some_and(|p| !PATH_TYPES.contains(&p)) {
            return Err(format!("path_type is one of {}", PATH_TYPES.join(", ")));
        }
        Ok(())
    }
}
