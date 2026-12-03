use super::*;

impl Game<'_> {
    /// `IAbstractBoatExtension.canBoatInFluid`: whether boat `entity` of type `kind` floats in
    /// `fluid`; `can_boat` arrives as the fluid's own answer.
    #[inline(never)]
    pub(in crate::game) fn native_can_boat_in_fluid(
        &self,
        kind: &str,
        entity: mod_api::EntityRef,
        fluid: &str,
        can_boat: &mut bool,
    ) {
        self.fire_can_boat_in_fluid(kind, entity, fluid, can_boat);
    }

    /// Whether the boat type `kind` has a part answering `can_boat_in_fluid`.
    pub(in crate::game) fn boat_fluid_listens(kind: &str) -> bool {
        let hook = mod_api::HookId::CanBoatInFluid;
        mod_api::__private::has_part_hook(hook)
            && mod_api::__private::entity_part_hooked(hook, "can_boat_in_fluid", kind)
    }
}
