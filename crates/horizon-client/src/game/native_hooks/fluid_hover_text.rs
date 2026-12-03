use super::*;

/// The hook points. Each does nothing in Horizon.
impl Game<'_> {
    /// `IFluidExtension.appendHoverText`: the lines the parts of fluid `call.fluid` add to the
    /// tooltip of `call.stack`. Client-side.
    #[inline(never)]
    pub(in crate::game) fn native_fluid_hover_text(
        &self,
        call: mod_api::__private::FluidHoverTextCall<'_>,
    ) {
        self.fire_fluid_hover_text(call);
    }
}
