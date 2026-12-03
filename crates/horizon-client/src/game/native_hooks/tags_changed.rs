use super::*;

impl Game<'_> {
    /// The tags `tags` of `registry` changed on this side since its last announcement
    /// (`IHolderSet.addInvalidationListener`'s route), before `native_tags_updated`.
    pub(in crate::game) fn native_tags_changed(
        &mut self,
        registry: &str,
        cause: mod_api::TagsUpdateCause,
        tags: &[String],
    ) {
        let phase = self.mod_phase.clone();
        let _reload = phase.reloading().expect("tags notice on its owning thread");
        self.fire_tags_changed(registry, cause, tags);
    }
}
