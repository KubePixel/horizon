use super::*;

impl Game<'_> {
    /// `IEntityExtension.onRemovedFromLevel`: the entity `entity` of type `kind` left the level.
    #[inline(never)]
    pub(in crate::game) fn native_removed_from_level(&self, kind: &str, entity: i32) {
        self.fire_removed_from_level(kind, entity);
    }

    /// Tells the entity type's parts that entity `id` left; nothing runs while no part listens.
    pub(in crate::game) fn part_removed_from_level(&self, id: u32, kind: &str) {
        let hook = mod_api::HookId::RemovedFromLevel;
        if mod_api::__private::has_part_hook(hook)
            && mod_api::__private::entity_part_hooked(hook, "removed_from_level", kind)
        {
            self.native_removed_from_level(kind, id as i32);
        }
    }
}
