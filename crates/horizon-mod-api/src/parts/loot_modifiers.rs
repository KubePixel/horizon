//! Concrete loot modifier type registration; the frozen table stays in the vocabulary.
use super::*;

impl LootModifiersRegistrar for PartRegistrar {
    fn loot_modifier_type(&mut self, id: &str, handler: Arc<dyn LootModifierHandler>) {
        let id = match self.owned_declaration_id(id) {
            Ok(id) => id,
            Err(error) => {
                self.refused.push(error);
                return;
            }
        };
        if self.parts.loot_modifiers.contains_key(id.as_str()) {
            self.refused.push(format!(
                "{} registered loot modifier type {id} twice",
                self.mod_id
            ));
        } else {
            self.parts
                .loot_modifiers
                .insert(id.into(), (self.mod_index, handler));
        }
    }
}
