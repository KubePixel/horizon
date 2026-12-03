use super::*;

impl Game<'_> {
    /// `IEntityExtension.copyAttachmentsFrom`: `entity` of type `kind` took over `from`'s
    /// attachments.
    #[inline(never)]
    pub(in crate::game) fn native_copy_attachments_from(
        &mut self,
        kind: &str,
        entity: mod_api::EntityRef,
        from: i32,
        was_death: bool,
    ) {
        self.fire_copy_attachments_from(kind, entity, from, was_death);
    }

    /// Tells the new entity's type's parts that it took `from`'s attachments; nothing runs while
    /// no part listens.
    pub(in crate::game) fn part_copy_attachments_from(
        &mut self,
        id: u32,
        kind: &str,
        from: u32,
        was_death: bool,
    ) {
        let hook = mod_api::HookId::CopyAttachmentsFrom;
        if mod_api::__private::has_part_hook(hook)
            && mod_api::__private::entity_part_hooked(hook, "copy_attachments_from", kind)
            && let Some(entity) = self.entity(id)
        {
            self.native_copy_attachments_from(kind, entity, from as i32, was_death);
        }
    }
}
