//! Admit a complete candidate before changing the live functions, tables or pack selection.
use super::{PackStack, registry_graph};
use mod_api::__private::reload::ReloadStageError;

/// The lines vanilla logs for a refused registry: an error when a reference does not bind, a
/// warning for the validation problems after it.
fn report_failure(error: &registry_graph::Error) {
    for line in &error.lines {
        if error.binding {
            log::error!("{line}");
        } else {
            log::warn!("{line}");
        }
    }
}

impl PackStack {
    /// `ReloadableServerRegistries.reload`: bind and validate the selected registries before the
    /// candidate is published (`/reload`, `/datapack`, a world's first open). A refusal leaves the
    /// previous library, content tables and timer queue live. The resolved predicate tags are kept
    /// for `admit_store`, which hands them to the predicate evaluator.
    ///
    /// A file whose `neoforge:conditions` fail is not a registry entry (`ConditionalOps`), so it
    /// is not bound or validated: `conditions` is the candidate's view, or vanilla's built-ins
    /// when none was staged (a registered handler is never run for this pass).
    pub(super) fn validate(
        &self,
        conditions: Option<&horizon_world::conditions::LoadConditions>,
    ) -> Result<&registry_graph::BoundTags, ReloadStageError> {
        if let Some(tags) = self.tags.get() {
            return Ok(tags);
        }
        let packs = self
            .builtin
            .iter()
            .chain(self.enabled_packs())
            .collect::<Vec<_>>();
        let vanilla;
        let conditions = match conditions.filter(|view| !view.has_registered()) {
            Some(view) => view,
            None => {
                vanilla = horizon_world::conditions::LoadConditions::vanilla();
                &vanilla
            }
        };
        // shortcut: item tags come from the root without the world's packs, which only `tag_empty` would read.
        let items = horizon_items::recipe_sources::root_item_facts(
            &self.resources,
            &horizon_world::loot::PackOverlay::NONE,
        );
        match registry_graph::check(&packs, conditions, Some(&items)) {
            Ok(tags) => Ok(self.tags.get_or_init(|| tags)),
            Err(error) => {
                report_failure(&error);
                Err(ReloadStageError::DataSource(error.to_string()))
            }
        }
    }
}
