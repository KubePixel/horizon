use super::*;

impl Game<'_> {
    /// The End's arrival platform is about to be built at `origin` in `dimension`
    /// (`EndPlatformFeature.createEndPlatform`); `drop_blocks` is whether the blocks it
    /// replaces drop. Set `cancel` to build nothing. Server-side.
    pub(in crate::game) fn native_end_platform_create(
        &mut self,
        dimension: &str,
        origin: [i32; 3],
        drop_blocks: bool,
        cancel: &mut bool,
    ) {
        self.fire_end_platform_create(dimension, origin, drop_blocks, cancel);
    }
}
