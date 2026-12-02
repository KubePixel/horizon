//! Validation for the configuration tasks mods register.
use super::*;

impl ConfigurationTasksRegistrar for PartRegistrar {
    fn register_configuration_task(
        &mut self,
        id: &str,
        task: Arc<dyn crate::IConfigurationTask>,
    ) -> Result<(), String> {
        let result = owned_declaration_id(self.mod_id, id).and_then(|id| {
            if self
                .parts
                .configuration_tasks
                .iter()
                .any(|(_, prior, _)| *prior == id)
            {
                Err(format!("configuration task {id} is registered twice"))
            } else {
                Ok(id)
            }
        });
        match result {
            Ok(id) => {
                self.parts.configuration_tasks.push((self.mod_id, id, task));
                Ok(())
            }
            Err(reason) => {
                let message = format!("mod {} configuration task {id:?}: {reason}", self.mod_id);
                self.refused.push(message.clone());
                Err(message)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Nothing;
    impl crate::IConfigurationTask for Nothing {
        fn start(&self, task: &mut dyn crate::ConfigurationTaskContext) -> Result<(), String> {
            task.finish();
            Ok(())
        }
    }

    #[test]
    fn tasks_are_owned_qualified_and_registered_once() {
        let mut r = PartRegistrar::new("mymod");
        r.register_configuration_task("sync_config", Arc::new(Nothing))
            .unwrap();
        assert!(
            r.register_configuration_task("mymod:sync_config", Arc::new(Nothing))
                .is_err()
        );
        assert!(
            r.register_configuration_task("other:task", Arc::new(Nothing))
                .is_err()
        );
        let ids: Vec<_> = r
            .parts
            .configuration_tasks
            .iter()
            .map(|(o, id, _)| (*o, id.as_str()))
            .collect();
        assert_eq!(ids, [("mymod", "mymod:sync_config")]);
        assert_eq!(r.refused.len(), 2);
    }
}
