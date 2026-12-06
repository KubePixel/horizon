//! Surface rules a mod registers in code, handed over once at startup: the material condition
//! types a rule's `if_true` names (`{"type": "modid:thing", ...}`) and the rules added to a
//! noise settings' surface rule. A condition runs on the worldgen worker threads while a
//! chunk's surface is built, so a type keeps no mutable state.
use super::{DecodeError, structure::processor::ProcessorRandom};
use horizon_core::nbt::Tag;
use std::collections::BTreeMap;
use std::sync::{Arc, OnceLock};

/// What a mod's condition reads for the block it decides: the material rule context, as the
/// executable's adapter shows it to the mod.
pub trait ModMaterialContext {
    /// The block being decided.
    fn block_pos(&self) -> [i32; 3];
    /// `MaterialRuleContext.stoneDepthAbove`.
    fn stone_depth_above(&self) -> i32;
    /// `MaterialRuleContext.stoneDepthBelow`.
    fn stone_depth_below(&self) -> i32;
    /// `MaterialRuleContext.surfaceDepth`.
    fn surface_depth(&self) -> i32;
    /// `MaterialRuleContext.waterHeight`, `i32::MIN` for none.
    fn water_height(&self) -> i32;
    /// The biome at the block, `None` when the surface cannot read one.
    fn biome(&mut self) -> Option<Arc<str>>;
    /// The named surface noise at the block's x and z, `None` when the game has none.
    fn noise(&mut self, name: &str) -> Option<f64>;
    /// A random of `name` positioned at the block, made anew by each call.
    fn positional_random(&mut self, name: &str) -> Box<dyn ProcessorRandom>;
}

/// A material condition type's engine side: vanilla's `MaterialCondition` subclass, as the
/// executable's adapter sees it.
pub trait ModMaterialConditionType: Send + Sync {
    /// Prepare a condition definition once at load; the game owns the JSON-to-NBT boundary.
    fn prepare_config(&self, config: &serde_json::Value) -> Result<Arc<Tag>, String>;
    /// `MaterialCondition.test`.
    fn matches(&self, config: &Arc<Tag>, context: &mut dyn ModMaterialContext) -> bool;
}

/// The installed condition types, `modid:thing` → type. Set once, before any world opens.
pub type ModMaterialConditionTypes = BTreeMap<String, Arc<dyn ModMaterialConditionType>>;

static TYPES: OnceLock<ModMaterialConditionTypes> = OnceLock::new();
static EMPTY: ModMaterialConditionTypes = BTreeMap::new();

#[cfg(test)]
thread_local! {
    /// The types a test installs, in place of the process-wide table.
    static TEST_TYPES: std::cell::Cell<Option<&'static ModMaterialConditionTypes>> =
        const { std::cell::Cell::new(None) };
}

/// Install the process-wide table once; a second installation keeps the first.
pub fn install_mod_material_condition_types(
    types: ModMaterialConditionTypes,
) -> Result<(), ModMaterialConditionTypes> {
    TYPES.set(types)
}

/// The installed condition types: empty until the executable installs the mods', and a test's
/// own while one is installed.
pub fn mod_material_condition_types() -> &'static ModMaterialConditionTypes {
    #[cfg(test)]
    if let Some(types) = TEST_TYPES.get() {
        return types;
    }
    TYPES.get().unwrap_or(&EMPTY)
}

#[cfg(test)]
/// Runs `with` over a test's own condition types, as the rule decoder reads them.
pub fn with_test_types<T>(types: &ModMaterialConditionTypes, with: impl FnOnce() -> T) -> T {
    let leaked: &'static ModMaterialConditionTypes = Box::leak(Box::new(types.clone()));
    let prev = TEST_TYPES.replace(Some(leaked));
    let out = with();
    TEST_TYPES.set(prev);
    out
}

/// A condition whose type a mod registered, with the definition that named it.
#[derive(Clone)]
pub struct ModCondition {
    pub(super) id: Arc<str>,
    pub(super) ty: Arc<dyn ModMaterialConditionType>,
    pub(super) config: Arc<Tag>,
    /// The definition as written, to encode it again.
    pub(super) json: Arc<serde_json::Value>,
}
impl std::fmt::Debug for ModCondition {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ModCondition")
            .field("type", &self.id)
            .finish()
    }
}
impl ModCondition {
    /// The condition `json` defines, when its `kind` is a type a mod registered: `None` for any
    /// other, so the vanilla decoders go on.
    pub(super) fn decode(kind: &str, json: &str) -> Option<Result<Self, DecodeError>> {
        let ty = mod_material_condition_types().get(kind)?;
        let decode = || {
            let value: serde_json::Value = serde_json::from_str(json)?;
            let config = ty.prepare_config(&value).map_err(DecodeError::Registry)?;
            Ok(Self {
                id: kind.into(),
                ty: ty.clone(),
                config,
                json: Arc::new(value),
            })
        };
        Some(decode())
    }
}

/// A surface rule a mod added to a noise settings.
#[derive(Clone, Debug)]
pub struct AddedSurfaceRule {
    /// The noise settings' id (`minecraft:overworld`).
    pub noise_settings: String,
    /// The rule as JSON: an object, or the id of a rule in the material rule registry.
    pub rule: String,
    /// The higher goes first.
    pub priority: i32,
}

static RULES: OnceLock<Vec<AddedSurfaceRule>> = OnceLock::new();

#[cfg(test)]
thread_local! {
    static TEST_RULES: std::cell::RefCell<Option<Vec<AddedSurfaceRule>>> =
        const { std::cell::RefCell::new(None) };
}

/// Install the process-wide added rules once; a second installation keeps the first.
pub fn install_added_surface_rules(
    rules: Vec<AddedSurfaceRule>,
) -> Result<(), Vec<AddedSurfaceRule>> {
    RULES.set(rules)
}

fn added_surface_rules() -> Vec<AddedSurfaceRule> {
    #[cfg(test)]
    if let Some(rules) = TEST_RULES.with(|r| r.borrow().clone()) {
        return rules;
    }
    RULES.get().cloned().unwrap_or_default()
}

#[cfg(test)]
/// Runs `with` over a test's own added rules.
pub fn with_test_added_rules<T>(rules: Vec<AddedSurfaceRule>, with: impl FnOnce() -> T) -> T {
    let prev = TEST_RULES.with(|r| r.replace(Some(rules)));
    let out = with();
    TEST_RULES.with(|r| *r.borrow_mut() = prev);
    out
}

/// Put the added rules in front of each named noise settings' surface rule: its
/// `material_rule` becomes a `sequence` of the added rules (higher priority first, registration
/// order among equals) and the rule it named. Settings that do not exist are skipped.
pub(super) fn add_surface_rules(
    rules: &mut BTreeMap<String, String>,
    settings: &mut BTreeMap<String, String>,
) {
    let mut added = added_surface_rules();
    added.sort_by_key(|rule| std::cmp::Reverse(rule.priority));
    let mut by_settings: BTreeMap<&str, Vec<&AddedSurfaceRule>> = BTreeMap::new();
    for rule in &added {
        by_settings
            .entry(&rule.noise_settings)
            .or_default()
            .push(rule);
    }
    for (name, added) in by_settings {
        let Some(mut value) = settings
            .get(name)
            .and_then(|json| serde_json::from_str::<serde_json::Value>(json).ok())
        else {
            continue;
        };
        let Some(original) = value["material_rule"].as_str().map(str::to_owned) else {
            continue;
        };
        let mut sequence: Vec<serde_json::Value> = added
            .iter()
            .filter_map(|rule| serde_json::from_str(&rule.rule).ok())
            .collect();
        sequence.push(serde_json::Value::String(original));
        let wrapped = format!("horizon:mod_surface/{}", name.replace(':', "/"));
        rules.insert(
            wrapped.clone(),
            serde_json::json!({"type": "minecraft:sequence", "sequence": sequence}).to_string(),
        );
        value["material_rule"] = serde_json::Value::String(wrapped);
        settings.insert(name.to_owned(), value.to_string());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::worldgen::{
        anchor::WorldGenerationContext,
        material_condition::{
            MaterialConditionRegistry, MaterialConditions, MaterialSurfaceQueries,
        },
    };
    use horizon_core::random::{LegacyRandom, RandomSource};

    /// Holds below the configured `y`, for plains, one block under the surface, and by a
    /// positional random that is the same for the same block.
    struct BelowInPlains;
    impl ModMaterialConditionType for BelowInPlains {
        fn prepare_config(&self, config: &serde_json::Value) -> Result<Arc<Tag>, String> {
            horizon_core::json_nbt::json_to_tag(config)
                .map(Arc::new)
                .map_err(|e| e.to_string())
        }
        fn matches(&self, config: &Arc<Tag>, context: &mut dyn ModMaterialContext) -> bool {
            let y = match config.get("y") {
                Some(Tag::Byte(y)) => i32::from(*y),
                _ => return false,
            };
            let first = context.positional_random("test").int(1000);
            let again = context.positional_random("test").int(1000);
            assert_eq!(first, again, "a positional random repeats for one block");
            context.block_pos()[1] < y
                && context.stone_depth_above() == 1
                && context.biome().as_deref() == Some("minecraft:plains")
                && context
                    .noise("minecraft:surface")
                    .is_some_and(f64::is_finite)
        }
    }

    struct Surface;
    impl MaterialSurfaceQueries for Surface {
        fn surface_depth(&mut self, _: i32, _: i32) -> i32 {
            3
        }
        fn surface_secondary(&mut self, _: i32, _: i32) -> f64 {
            0.0
        }
        fn biome(
            &mut self,
            _: horizon_core::position::BlockPos,
        ) -> Result<Option<Arc<str>>, crate::worldgen::material_condition::MaterialRuleError>
        {
            Ok(Some("minecraft:plains".into()))
        }
        fn bind_noise(
            &mut self,
            _: &str,
        ) -> Result<Arc<dyn horizon_core::noise::Noise>, DecodeError> {
            Ok(Arc::new(
                horizon_core::noise::SimplexNoise::with_skipped_offsets(
                    &mut LegacyRandom::new(1),
                    true,
                ),
            ))
        }
    }

    /// A rule condition naming a mod's type decodes and is tested for each block with the
    /// block's own context, and round-trips as written.
    #[test]
    fn a_mod_condition_reads_the_blocks_context() {
        let types: ModMaterialConditionTypes = BTreeMap::from([(
            "testmod:below".to_owned(),
            Arc::new(BelowInPlains) as Arc<dyn ModMaterialConditionType>,
        )]);
        let json = r#"{"type":"testmod:below","y":70}"#;
        with_test_types(&types, || {
            let condition = MaterialConditionRegistry::default().decode(json).unwrap();
            assert_eq!(
                serde_json::from_str::<serde_json::Value>(&condition.to_json().unwrap()).unwrap(),
                serde_json::from_str::<serde_json::Value>(json).unwrap()
            );
            let mut conditions = MaterialConditions::<LegacyRandom, _>::new(
                WorldGenerationContext::new(-64, 384, 63),
                LegacyRandom::new(7).fork_positional(),
                Surface,
            );
            let index = conditions.add(condition).unwrap();
            conditions.update_xz(5, 5, 0, 0);
            conditions.update_y(1, 4, i32::MIN, 64);
            assert!(conditions.test(index).unwrap());
            conditions.update_y(2, 3, i32::MIN, 64);
            assert!(!conditions.test(index).unwrap(), "stone depth 2 is not 1");
            conditions.update_y(1, 4, i32::MIN, 80);
            assert!(!conditions.test(index).unwrap(), "y 80 is not below 70");
        });
        // Without the mod's registration the type is refused, as an unknown vanilla one.
        assert!(MaterialConditionRegistry::default().decode(json).is_err());
    }

    /// Added rules go in front of the settings' own, the higher priority first, and settings
    /// the pack lacks are left alone.
    #[test]
    fn added_surface_rules_wrap_the_settings_rule_by_priority() {
        let mut rules = BTreeMap::from([("minecraft:overworld".to_owned(), "{}".to_owned())]);
        let mut settings = BTreeMap::from([(
            "minecraft:overworld".to_owned(),
            r#"{"sea_level":63,"material_rule":"minecraft:overworld"}"#.to_owned(),
        )]);
        let rule = |settings: &str, rule: &str, priority| AddedSurfaceRule {
            noise_settings: settings.to_owned(),
            rule: rule.to_owned(),
            priority,
        };
        with_test_added_rules(
            vec![
                rule(
                    "minecraft:overworld",
                    r#"{"type":"minecraft:block","tag":"low"}"#,
                    1,
                ),
                rule("minecraft:overworld", "\"test:high\"", 9),
                rule("minecraft:nether", "\"test:lost\"", 0),
            ],
            || add_surface_rules(&mut rules, &mut settings),
        );
        let overworld: serde_json::Value =
            serde_json::from_str(&settings["minecraft:overworld"]).unwrap();
        assert_eq!(overworld["sea_level"], 63);
        assert_eq!(
            overworld["material_rule"],
            "horizon:mod_surface/minecraft/overworld"
        );
        let wrapped: serde_json::Value =
            serde_json::from_str(&rules["horizon:mod_surface/minecraft/overworld"]).unwrap();
        assert_eq!(
            wrapped["sequence"],
            serde_json::json!(["test:high", {"type":"minecraft:block","tag":"low"}, "minecraft:overworld"])
        );
        assert_eq!(rules.len(), 2);
        assert_eq!(settings.len(), 1);
    }
}
