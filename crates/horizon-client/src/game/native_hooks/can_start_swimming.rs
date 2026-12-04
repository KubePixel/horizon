use super::*;

impl Game<'_> {
    /// `IEntityExtension.canStartSwimming`: whether mob `entity` of type `kind` swims in the
    /// fluid it is in; `swims` arrives as the fluid's answer.
    #[inline(never)]
    pub(in crate::game) fn native_can_start_swimming(
        &self,
        kind: &str,
        entity: mod_api::EntityRef,
        swims: &mut bool,
    ) {
        self.fire_can_start_swimming(kind, entity, swims);
    }

    /// `IEntityExtension.getFluidMotionScale`: the stroke scale of mob `entity` of type `kind`
    /// in `fluid`; `scale` arrives as the fluid's own.
    #[inline(never)]
    pub(in crate::game) fn native_fluid_motion_scale(
        &self,
        kind: &str,
        entity: mod_api::EntityRef,
        fluid: &str,
        scale: &mut f64,
    ) {
        self.fire_fluid_motion_scale(kind, entity, fluid, scale);
    }

    /// Sets each mob's swim and stroke-scale answers from the entity parts, once a tick before it
    /// moves; every mob's answer is cleared while no part listens.
    pub(in crate::game) fn sync_fluid_parts(&mut self) {
        let swim = mod_api::HookId::CanStartSwimming;
        let scale = mod_api::HookId::FluidMotionScale;
        let per_fluid = mod_api::HookId::EntityCanSwimInFluid;
        let (any_swim, any_scale, any_per_fluid) = (
            mod_api::__private::has_part_hook(swim),
            mod_api::__private::has_part_hook(scale),
            mod_api::__private::has_part_hook(per_fluid),
        );
        if !any_swim && !any_scale && !any_per_fluid {
            for m in &mut self.mobs {
                m.extra.swim_ask = None;
                m.extra.fluid_scale_ask = None;
            }
            return;
        }
        let answers: Vec<(Option<bool>, Option<f64>)> = self
            .mobs
            .iter()
            .map(|m| {
                let in_fluid = m.fluids.in_water
                    || m.fluids.in_lava
                    || m.fluids.modded.swims
                    || any_per_fluid && m.fluids.modded.heights[0].is_some();
                let kind = &*m.kind.id;
                let asks_swim = any_swim
                    && mod_api::__private::entity_part_hooked(swim, "can_start_swimming", kind);
                let asks_scale = any_scale
                    && mod_api::__private::entity_part_hooked(scale, "fluid_motion_scale", kind);
                let asks_fluid = any_per_fluid
                    && mod_api::__private::entity_part_hooked(
                        per_fluid,
                        "entity_can_swim_in_fluid",
                        kind,
                    );
                if !in_fluid || !(asks_swim || asks_scale || asks_fluid) {
                    return (None, None);
                }
                let Some(entity) = self.entity(m.id) else {
                    return (None, None);
                };
                let default = m.fluids.in_water || m.fluids.modded.swims && !m.fluids.in_lava;
                let mut swims = default;
                if asks_fluid {
                    // `canSwimInFluidType` for each fluid it is in: it swims if any lets it.
                    let mut fluids = Vec::new();
                    if m.fluids.in_water {
                        fluids.push(("minecraft:water".to_owned(), true));
                    }
                    if m.fluids.in_lava {
                        fluids.push(("minecraft:lava".to_owned(), false));
                    }
                    for (f, _) in m.fluids.modded.heights.iter().flatten() {
                        fluids.push((f.get().id.to_string(), f.get().props.can_swim));
                    }
                    swims = fluids.into_iter().any(|(fluid, mut can)| {
                        crate::motion::native_entity_can_swim_in_fluid(
                            &self.loop_context,
                            m.id,
                            kind,
                            &fluid,
                            false,
                            &mut can,
                        );
                        can
                    });
                }
                if asks_swim {
                    self.native_can_start_swimming(kind, entity, &mut swims);
                }
                let mut stroke = None;
                if asks_scale {
                    let fluid = if m.fluids.in_water {
                        "minecraft:water".to_owned()
                    } else if let Some((f, _)) = m.fluids.modded.heights.iter().flatten().next() {
                        f.get().id.to_string()
                    } else {
                        "minecraft:lava".to_owned()
                    };
                    let own = if m.fluids.in_water {
                        0.014
                    } else {
                        m.fluids.modded.scale
                    };
                    let mut s = own;
                    self.native_fluid_motion_scale(kind, entity, &fluid, &mut s);
                    if s.is_finite() && s >= 0.0 && s != own {
                        stroke = Some(s);
                    }
                }
                ((swims != default).then_some(swims), stroke)
            })
            .collect();
        for (m, (swims, stroke)) in self.mobs.iter_mut().zip(answers) {
            m.extra.swim_ask = swims;
            m.extra.fluid_scale_ask = stroke;
        }
    }
}
