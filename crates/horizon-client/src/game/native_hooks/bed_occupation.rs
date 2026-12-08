use super::*;

impl Game<'_> {
    /// The bed at `pos` of `dimension` is about to be marked `occupied` or freed for `sleeper`;
    /// a mod that handled it sets `canceled`. Server-side.
    pub(in crate::game) fn native_bed_occupation(
        &mut self,
        dimension: &str,
        pos: [i32; 3],
        sleeper: Option<LivingRef>,
        occupied: bool,
        canceled: &mut bool,
    ) {
        self.fire_bed_occupation(dimension, pos, sleeper, occupied, canceled);
    }
}
