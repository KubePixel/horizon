//! The keys a native mod registers on Options > Controls.

use crate::ClientModifiers;
/// The screens in which two mappings can conflict.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
#[derive(horizon_mod_api_macros::Wire)]
pub enum KeyConflictContext {
    /// Conflicts on every screen.
    #[default]
    Universal,
    /// Conflicts while playing.
    InGame,
    /// Conflicts in a GUI.
    Gui,
}
impl KeyConflictContext {
    /// Whether these screen contexts overlap.
    pub fn conflicts(self, other: Self) -> bool {
        self == Self::Universal || other == Self::Universal || self == other
    }
}
#[cfg(test)]
mod context_tests {
    use super::KeyConflictContext::*;
    #[test]
    fn key_context_case_order() {
        assert_eq!([Universal as u8, InGame as u8, Gui as u8], [0, 1, 2]);
        assert!(Universal.conflicts(Gui));
        assert!(!InGame.conflicts(Gui));
    }
}

/// A key a mod registers through `Registrar::register_key_mapping`: it is listed under the mod's name on
/// Options > Controls, and the player's binding and reset are kept by mod id in `horizon-mods.txt`.
/// Its default is `key` with `modifiers` held; shift, control and alt are bound, super is not.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
#[derive(horizon_mod_api_macros::Wire)]
pub struct KeyRegistration {
    /// The key's id, unique within its mod (`zoom`).
    pub id: String,
    /// The translation key for the label Controls shows.
    pub label: String,
    /// The default key (`key.keyboard.z`).
    pub key: String,
    /// The default modifiers, in GLFW's input-event encoding (shift 1, control 2, alt 4).
    pub modifiers: ClientModifiers,
    /// The category translation key within its mod's heading; empty for none.
    pub category: String,
    /// When this mapping can conflict with another binding.
    pub context: KeyConflictContext,
}

impl KeyRegistration {
    /// Sets the conflict context.
    pub fn context(mut self, context: KeyConflictContext) -> Self {
        self.context = context;
        self
    }
    /// Key `id` of the registering mod, bound to `key` with no modifiers and labelled `id`.
    pub fn new(id: &str, key: &str) -> Self {
        Self {
            id: id.to_owned(),
            label: id.to_owned(),
            key: key.to_owned(),
            modifiers: ClientModifiers::default(),
            category: String::new(),
            context: KeyConflictContext::Universal,
        }
    }

    /// Sets the label translation key Controls shows.
    pub fn label(mut self, label: &str) -> Self {
        self.label = label.to_owned();
        self
    }

    /// Sets the modifiers the default binding holds.
    pub fn modifiers(mut self, modifiers: ClientModifiers) -> Self {
        self.modifiers = modifiers;
        self
    }

    /// Sets the category translation key the binding is listed under.
    pub fn category(mut self, category: &str) -> Self {
        self.category = category.to_owned();
        self
    }
}

/// One key binding entry (Vanilla, Horizon, or Mod) returned by [`ClientHost::all_keybinds`].
#[derive(Clone, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
#[derive(horizon_mod_api_macros::Wire)]
pub struct RegisteredKeyBind {
    /// Owner mod id (`""` for Vanilla/Horizon mappings, e.g. `"autofish"` or `"ipn"`).
    pub owner: String,
    /// Owner display title (`"Minecraft"`, `"Horizon"`, or the mod's display title).
    pub owner_title: String,
    /// Binding id (`"key.forward"` for vanilla/horizon; `"toggle"` for a mod mapping).
    pub id: String,
    /// Human-readable action label (already translated via client language table).
    pub label: String,
    /// Category label (already translated via client language table, or empty if uncategorized).
    pub category: String,
    /// Current key or mouse button name (`"key.keyboard.w"`, `"key.mouse.left"`, `"key.keyboard.unknown"`).
    pub key: String,
    /// Current modifier bitmask (`1` Shift, `2` Ctrl, `4` Alt; always `0` for vanilla bindings).
    pub modifiers: u32,
    /// Default key name (`"key.keyboard.w"`, ...).
    pub default_key: String,
    /// Default modifier bitmask.
    pub default_modifiers: u32,
    /// Conflict scene declared for this binding (`Universal`, `InGame`, `Gui`).
    pub context: KeyConflictContext,
}

impl RegisteredKeyBind {
    /// NeoForge's `KeyMapping.hasKeyModifierConflict`: the two mappings' conflict contexts overlap
    /// and one's modifier set holds the other's key (a mapping on Shift against one bound to
    /// Shift + Z). Two mappings on the same key are a plain conflict, not this one.
    pub fn has_key_modifier_conflict(&self, other: &Self) -> bool {
        let held_by = |modifiers: u32, key: &str| {
            [(1, "shift"), (2, "control"), (4, "alt")]
                .iter()
                .any(|&(bit, name)| {
                    modifiers & bit != 0
                        && (key == format!("key.keyboard.left.{name}")
                            || key == format!("key.keyboard.right.{name}"))
                })
        };
        self.context.conflicts(other.context)
            && (held_by(self.modifiers, &other.key) || held_by(other.modifiers, &self.key))
    }
}
#[cfg(test)]
mod modifier_conflict_tests {
    use super::*;
    fn bind(key: &str, modifiers: u32, context: KeyConflictContext) -> RegisteredKeyBind {
        let mut b = RegisteredKeyBind::default();
        b.key = key.to_owned();
        b.modifiers = modifiers;
        b.context = context;
        b
    }
    #[test]
    fn a_modifier_set_holding_the_other_key_conflicts_in_overlapping_contexts() {
        use KeyConflictContext::*;
        let sneak = bind("key.keyboard.left.shift", 0, InGame);
        let boost = bind("key.keyboard.z", 1, Universal);
        assert!(sneak.has_key_modifier_conflict(&boost));
        assert!(boost.has_key_modifier_conflict(&sneak));
        assert!(!bind("key.keyboard.z", 2, Universal).has_key_modifier_conflict(&sneak));
        assert!(!sneak.has_key_modifier_conflict(&bind("key.keyboard.z", 1, Gui)));
    }
}
