//! NeoForge's global loot modifiers as data: `data/neoforge/loot_modifiers/global_loot_modifiers.json`
//! lists modifier ids, each `data/<ns>/loot_modifiers/<path>.json` names a type a mod registered
//! (`Registrar::loot_modifier_type`) with `conditions` and the type's own fields.
use super::*;
use horizon_gameplay::api_values::TryIntoEngine;
use mod_api::LootDrops;
use serde_json::Value;

/// One listed modifier, read when the world's tables load.
pub(in crate::game) struct LootModifier {
    id: String,
    kind: String,
    conditions: Value,
    /// The file's JSON text, handed to the type's handler.
    fields: String,
}

const LIST: &str = "loot_modifiers/neoforge:global_loot_modifiers";

/// The modifiers the packs list, in list order. Bad files are logged and left out.
pub(in crate::game) fn read_loot_modifiers(files: &[(String, Vec<Vec<u8>>)]) -> Vec<LootModifier> {
    let find = |key: &str| files.iter().find(|(k, _)| k == key).map(|(_, f)| f);
    let mut ids: Vec<String> = Vec::new();
    for bytes in find(LIST).into_iter().flatten() {
        let Ok(list) = serde_json::from_slice::<Value>(bytes) else {
            log::warn!("Horizon: global_loot_modifiers.json is not valid JSON; skipped");
            continue;
        };
        if list["replace"].as_bool() == Some(true) {
            ids.clear();
        }
        ids.extend(
            list["entries"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(|e| e.as_str().map(str::to_owned)),
        );
    }
    ids.into_iter()
        .filter_map(|id| {
            let Some(bytes) = find(&format!("loot_modifiers/{id}")).and_then(|f| f.last()) else {
                log::warn!("Horizon: loot modifier {id} is listed but has no file; skipped");
                return None;
            };
            let Ok(file) = serde_json::from_slice::<Value>(bytes) else {
                log::warn!("Horizon: loot modifier {id} is not valid JSON; skipped");
                return None;
            };
            let Some(kind) = file["type"].as_str().map(str::to_owned) else {
                log::warn!("Horizon: loot modifier {id} has no type; skipped");
                return None;
            };
            Some(LootModifier {
                id,
                kind,
                conditions: file.get("conditions").cloned().unwrap_or(Value::Null),
                fields: String::from_utf8_lossy(bytes).into_owned(),
            })
        })
        .collect()
}

impl Game<'_> {
    /// Whether the world's packs list any modifier (the roll's drops are then worth collecting).
    pub(in crate::game) fn has_loot_modifiers(&self) -> bool {
        self.world_tables
            .as_ref()
            .is_some_and(|t| !t.loot_modifiers.is_empty())
    }
    /// Run the listed modifiers over `drops`, in list order, before the `loot_drops` listeners.
    pub(in crate::game) fn apply_loot_modifiers(
        &mut self,
        context: &LootDrops<'_>,
        drops: &mut Vec<ItemStack>,
    ) {
        let Some(tables) = self.world_tables.as_ref() else {
            return;
        };
        if tables.loot_modifiers.is_empty() {
            return;
        }
        let items = &*tables.items;
        let block = context
            .block
            .and_then(|(_, state)| state.try_into_engine(&()).ok())
            .and_then(|id| self.pack.assets.registry.state(id));
        let held = context
            .tool
            .and_then(|tool| tool.try_into_engine(items).ok());
        let params = horizon_client::items::ModifierConditionParams {
            table: context.table,
            block: block.map(|b| (b.name.as_str(), &b.properties)),
            held: held.as_ref(),
            explosion: context.explosion,
            player: context.player.is_some(),
        };
        let seed = context.origin.iter().fold(7i64, |s, c| {
            s.wrapping_mul(31).wrapping_add(c.to_bits() as i64)
        });
        let mut random = horizon_core::random::LegacyRandom::new(seed);
        let ctx = mod_api::LootModifierContext::from_drops(context);
        let mut current = drops.clone();
        for modifier in &tables.loot_modifiers {
            let Some(handler) = mod_api::__private::game::loot_modifier_handler(&modifier.kind)
            else {
                log::warn!(
                    "Horizon: loot modifier {} has unknown type {}; skipped",
                    modifier.id,
                    modifier.kind
                );
                continue;
            };
            if !items.loot_modifier_condition(&modifier.conditions, params, &mut random) {
                continue;
            }
            let Ok(api) = current
                .iter()
                .map(TryIntoApi::try_into_api)
                .collect::<std::result::Result<Vec<_>, _>>()
            else {
                continue;
            };
            match handler.apply(api, ctx.clone(), &modifier.fields) {
                Ok(out) => match out
                    .iter()
                    .map(|s| s.try_into_engine(items))
                    .collect::<std::result::Result<Vec<_>, _>>()
                {
                    Ok(stacks) => current = stacks,
                    Err(e) => log::warn!(
                        "Horizon: loot modifier {} returned a bad stack: {e:?}",
                        modifier.id
                    ),
                },
                Err(e) => log::warn!("Horizon: loot modifier {} failed: {e}", modifier.id),
            }
        }
        *drops = current;
    }
}
