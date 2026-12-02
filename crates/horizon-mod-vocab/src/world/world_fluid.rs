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
        for (key, sound) in [
            ("bucket_fill_sound", &self.bucket_fill_sound),
            ("bucket_empty_sound", &self.bucket_empty_sound),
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
        Ok(())
    }
}
