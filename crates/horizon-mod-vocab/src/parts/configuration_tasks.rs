//! The configuration tasks mods registered (`docs/design/mod-api/configuration-tasks.md`).
use super::*;

/// Every registered configuration task, in registration order: each registering mod, the task's
/// id and the task.
pub fn configuration_tasks() -> &'static [(&'static str, String, Arc<dyn crate::IConfigurationTask>)]
{
    installed().map_or(&[], |installed| &installed.keys.configuration_tasks)
}

/// Registrar operations for configuration tasks.
pub trait ConfigurationTasksRegistrar {
    /// Register configuration task `id` (`<namespace>:<path>` in a namespace the calling mod owns,
    /// or a bare path in its own) from `Hooks::register` (NeoForge's
    /// `RegisterConfigurationTasksEvent`): `task` runs for every joining client after the game's
    /// own tasks, in registration order, before the client plays. An invalid or repeated id comes
    /// back as the error and refuses the mods at startup.
    fn register_configuration_task(
        &mut self,
        id: &str,
        task: Arc<dyn crate::IConfigurationTask>,
    ) -> Result<(), String>;
}
