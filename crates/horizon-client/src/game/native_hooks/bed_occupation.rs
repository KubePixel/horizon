use super::*;

impl Game<'_> {
    /// The bed at `pos` of `dimension` is about to be marked `occupied` or freed; a mod that
    /// handled it sets `canceled`. Server-side.
    pub(in crate::game) fn native_bed_occupation(
        &mut self,
        dimension: &str,
        pos: [i32; 3],
        occupied: bool,
        canceled: &mut bool,
    ) {
        self.fire_bed_occupation(dimension, pos, occupied, canceled);
    }
}
