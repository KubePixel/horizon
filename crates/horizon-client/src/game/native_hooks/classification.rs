use super::*;

impl Game<'_> {
    /// `IEntityExtension.getClassification`: the category of `entity`, of type `kind`, which
    /// the type's parts may change.
    #[inline(never)]
    pub(in crate::game) fn native_classification(
        &self,
        kind: &str,
        entity: mod_api::EntityRef,
        category: &mut mod_api::MobCategory,
    ) {
        self.fire_classification(kind, entity, category);
    }

    /// Asks the entity type's parts to change `category`; nothing runs while no part listens.
    pub(in crate::game) fn part_classification(
        &self,
        entity: mod_api::EntityRef,
        category: &mut mod_api::MobCategory,
    ) {
        let hook = mod_api::HookId::Classification;
        if !mod_api::__private::has_part_hook(hook) {
            return;
        }
        let Some(kind) = self.rider_part_kind(entity.id()) else {
            return;
        };
        if mod_api::__private::entity_part_hooked(hook, "classification", &kind) {
            self.native_classification(&kind, entity, category);
        }
    }
}
