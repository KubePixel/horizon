use super::*;

impl Game<'_> {
    /// `IEntityExtension.onAddedToLevel`: `entity` of type `kind` joined the level.
    #[inline(never)]
    pub(in crate::game) fn native_added_to_level(&self, kind: &str, entity: mod_api::EntityRef) {
        self.fire_added_to_level(kind, entity);
    }

    /// Tells the entity type's parts that entity `id` joined; nothing runs while no part listens.
    pub(in crate::game) fn part_added_to_level(&self, id: u32, kind: &str) {
        let hook = mod_api::HookId::AddedToLevel;
        if mod_api::__private::has_part_hook(hook)
            && mod_api::__private::entity_part_hooked(hook, "added_to_level", kind)
            && let Some(entity) = self.entity(id)
        {
            self.native_added_to_level(kind, entity);
        }
    }
}
