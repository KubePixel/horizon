//! Entity water-entry effects and current forces around immersion updates.
use crate::entity_fluid::{
    CurrentTarget, EntityFluidInteraction, FluidInteractionError, FluidInteractionWorld, FluidTagId,
};
type WorldError<W> = <W as FluidInteractionWorld>::Error;
pub trait EntityFluidTickWorld:
    FluidInteractionWorld + CurrentTarget<Error = WorldError<Self>>
{
    fn is_pushed_by_fluid(&mut self) -> Result<bool, WorldError<Self>>;
    fn reset_fall_distance(&mut self) -> Result<(), WorldError<Self>>;
    fn was_touching_water(&self) -> bool;
    fn first_tick(&self) -> bool;
    fn water_splash(&mut self) -> Result<(), WorldError<Self>>;
    fn set_was_touching_water(&mut self, value: bool);
    /// What a fluid's `fall_distance_modifier` does to the fall: the default resets it for 0 and
    /// leaves it otherwise; a world that keeps the distance multiplies it.
    fn scale_fall_distance(&mut self, factor: f32) -> Result<(), WorldError<Self>> {
        if factor == 0.0 {
            self.reset_fall_distance()
        } else {
            Ok(())
        }
    }
    /// An entity entered a mod fluid that declares a `splash_sound`: the world plays it as it
    /// plays water's splash. Nothing by default.
    fn mod_fluid_splash(&mut self, _sound: &'static str) -> Result<(), WorldError<Self>> {
        Ok(())
    }
    fn fast_lava(&mut self) -> Result<bool, WorldError<Self>>;
}
/// The `splash_sound` of the first mod fluid the entity is in that declares one.
fn mod_splash_sound(interaction: &EntityFluidInteraction) -> Option<&'static str> {
    interaction
        .trackers()
        .iter()
        .filter(|t| t.height > 0.0)
        .find_map(|t| t.fluid.mod_fluid()?.get().splash_sound.as_deref())
}
/// The push predicate is queried twice: before resetting immersion state and
/// after water-entry effects. Water/lava membership is captured before effects.
pub fn update<W: EntityFluidTickWorld>(
    interaction: &mut EntityFluidInteraction,
    world: &mut W,
    water: FluidTagId,
    lava: FluidTagId,
    budget: usize,
) -> Result<bool, FluidInteractionError<WorldError<W>>> {
    let ignore = !world
        .is_pushed_by_fluid()
        .map_err(FluidInteractionError::World)?;
    let splash_before = mod_splash_sound(interaction);
    let changed = interaction.update(world, ignore, budget)?;
    let in_water = interaction.is_in_fluid(world, water);
    let in_lava = interaction.is_in_fluid(world, lava);
    if in_water {
        world
            .reset_fall_distance()
            .map_err(FluidInteractionError::World)?;
        if !world.was_touching_water() && !world.first_tick() {
            world.water_splash().map_err(FluidInteractionError::World)?;
        }
    }
    if let Some(sound) = mod_splash_sound(interaction)
        && splash_before.is_none()
        && !world.first_tick()
    {
        world
            .mod_fluid_splash(sound)
            .map_err(FluidInteractionError::World)?;
    }
    // A mod fluid's own fall modifier, as `FluidType.getFallDistanceModifier`.
    let modifier = interaction
        .trackers()
        .iter()
        .filter(|t| t.height > 0.0)
        .filter_map(|t| t.fluid.mod_props())
        .map(|p| p.fall_distance_modifier)
        .reduce(f32::min);
    if let Some(factor) = modifier.filter(|f| *f != 1.0) {
        world
            .scale_fall_distance(factor)
            .map_err(FluidInteractionError::World)?;
    }
    world.set_was_touching_water(in_water);
    if world
        .is_pushed_by_fluid()
        .map_err(FluidInteractionError::World)?
    {
        if in_water {
            interaction
                .apply_current(world, water, 0.014)
                .map_err(FluidInteractionError::World)?;
        }
        if in_lava {
            let speed = if world.fast_lava().map_err(FluidInteractionError::World)? {
                0.007
            } else {
                0.0023333333333333335
            };
            interaction
                .apply_current(world, lava, speed)
                .map_err(FluidInteractionError::World)?;
        }
        if let Some(scale) = interaction.mod_current_scale() {
            interaction
                .apply_current(world, FluidTagId::MOD, scale)
                .map_err(FluidInteractionError::World)?;
        }
    }
    Ok(changed)
}
