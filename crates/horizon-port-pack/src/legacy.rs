//! Data of mods made for Minecraft 1.20.1 up to 26.3, upgraded one release at a
//! time. Each [`STEP`] is the data format change of one release (from the
//! minecraft.wiki pages of 1.20.2 to 1.21.5, the data pack format changelogs and the
//! NeoForge primers); a file made for `from` goes through every step newer than it, in
//! order, and then through the 1.21.1 to 26.3 upgrades of [`crate::carry`]. A loader step
//! ([`forge_to_neoforge`]) comes first for Forge jars. What a step cannot convert is
//! said in `notes`, never dropped.
//!
//! The steps work on the JSON of a data file, by the shape of what they find, so a file
//! already in a newer shape passes through unchanged.
use crate::source::Mc;
use serde_json::{Map, Value, json};

/// What kind of data file a JSON value is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Recipe,
    /// Loot tables, item modifiers, predicates and advancements: anything holding loot
    /// functions, loot conditions or item predicates.
    Loot,
    Tag,
}

/// The kind of a data file by its (1.21-named) path under `data/`, if the steps read it.
pub fn kind_of(rest: &str) -> Option<Kind> {
    let folder = rest.split('/').next()?;
    match folder {
        "recipe" => Some(Kind::Recipe),
        "loot_table" | "item_modifier" | "predicate" | "advancement" => Some(Kind::Loot),
        "tags" => Some(Kind::Tag),
        _ => None,
    }
}

type Notes = Vec<String>;

/// One release's change to data.
pub struct Step {
    pub since: Mc,
    pub label: &'static str,
    run: fn(Kind, &mut Value, &mut Notes),
}

/// The steps, oldest first. 1.20.2 and 1.20.3 changed no data a mod ships except ids.
pub const STEPS: [Step; 5] = [
    Step {
        since: Mc(1, 20, 5),
        label: "1.20.5 item components",
        run: step_1_20_5,
    },
    Step {
        since: Mc(1, 21, 0),
        label: "1.21 attribute ids, loot targets and conditions",
        run: step_1_21,
    },
    Step {
        since: Mc(1, 21, 2),
        label: "1.21.2 attribute names and fire resistance",
        run: step_1_21_2,
    },
    Step {
        since: Mc(1, 21, 4),
        label: "1.21.4 custom model data",
        run: step_1_21_4,
    },
    Step {
        since: Mc(1, 21, 5),
        label: "1.21.5 component shapes",
        run: step_1_21_5,
    },
];

/// Ids vanilla renamed, with the release that did.
const RENAMED: [(Mc, &str, &str); 3] = [
    (Mc(1, 20, 3), "minecraft:grass", "minecraft:short_grass"),
    (Mc(1, 20, 5), "minecraft:scute", "minecraft:turtle_scute"),
    (
        Mc(1, 20, 5),
        "minecraft:sweeping",
        "minecraft:sweeping_edge",
    ),
];

/// The labels of the steps `from` goes through, oldest first (the loader step not counted).
pub fn steps_after(from: Mc) -> Vec<&'static str> {
    STEPS
        .iter()
        .filter(|s| from < s.since)
        .map(|s| s.label)
        .collect()
}

/// `v`, made for `from` (by a Forge jar when `forge`), upgraded to the shape the 1.21.1 to
/// 26.3 upgrades of the carry read. Whether anything changed; the steps' notes are added to `notes`.
pub fn upgrade(kind: Kind, v: &mut Value, from: Mc, forge: bool, notes: &mut Notes) -> bool {
    let before = v.clone();
    if forge {
        forge_to_neoforge(kind, v, notes);
    }
    for step in STEPS.iter().filter(|s| from < s.since) {
        (step.run)(kind, v, notes);
    }
    // After the steps: the ids in components they made from NBT are renamed too.
    for (since, old, new) in RENAMED {
        if from < since {
            rename_id(v, old, new);
        }
    }
    notes.sort();
    notes.dedup();
    *v != before
}

/// Every string that is `old` (or the tag `#old`) set to `new`.
fn rename_id(v: &mut Value, old: &str, new: &str) {
    match v {
        Value::String(s) => {
            if s == old {
                *s = new.to_owned();
            } else if s.strip_prefix('#') == Some(old) {
                *s = format!("#{new}");
            }
        }
        Value::Array(a) => a.iter_mut().for_each(|x| rename_id(x, old, new)),
        Value::Object(o) => {
            // A map keyed by id (`levels`, `enchantments`).
            if o.contains_key(old) && !o.contains_key(new) {
                let x = o.remove(old).unwrap_or_default();
                o.insert(new.to_owned(), x);
            }
            o.values_mut().for_each(|x| rename_id(x, old, new));
        }
        _ => {}
    }
}

/// `f` on `v` and everything in it, parents first.
fn walk(v: &mut Value, f: &mut dyn FnMut(&mut Value)) {
    f(v);
    match v {
        Value::Array(a) => a.iter_mut().for_each(|x| walk(x, f)),
        Value::Object(o) => o.values_mut().for_each(|x| walk(x, f)),
        _ => {}
    }
}

fn strip(id: &str) -> &str {
    id.strip_prefix("minecraft:").unwrap_or(id)
}

// ---- NBT as 1.20.1 wrote it ------------------------------------------------------------

/// SNBT (`{Damage:5,display:{Name:'{"text":"x"}'}}`) as JSON. Number suffixes and typed
/// arrays are read, their types not kept; `true` and `false` stay booleans.
pub fn parse_snbt(text: &str) -> Option<Value> {
    let mut p = Snbt {
        s: text.as_bytes(),
        i: 0,
    };
    let v = p.value(0)?;
    p.ws();
    (p.i == p.s.len()).then_some(v)
}

struct Snbt<'a> {
    s: &'a [u8],
    i: usize,
}

impl Snbt<'_> {
    fn ws(&mut self) {
        while self.s.get(self.i).is_some_and(u8::is_ascii_whitespace) {
            self.i += 1;
        }
    }

    fn eat(&mut self, c: u8) -> bool {
        self.ws();
        let hit = self.s.get(self.i) == Some(&c);
        self.i += usize::from(hit);
        hit
    }

    fn quoted(&mut self, q: u8) -> Option<String> {
        self.i += 1;
        let mut out = Vec::new();
        loop {
            let c = *self.s.get(self.i)?;
            self.i += 1;
            match c {
                b'\\' => out.push(*self.s.get(self.i)?),
                c if c == q => return String::from_utf8(out).ok(),
                c => out.push(c),
            }
            if c == b'\\' {
                self.i += 1;
            }
        }
    }

    fn bare(&mut self) -> Option<&str> {
        let from = self.i;
        while self
            .s
            .get(self.i)
            .is_some_and(|c| c.is_ascii_alphanumeric() || b"_-.+".contains(c))
        {
            self.i += 1;
        }
        (self.i > from)
            .then(|| std::str::from_utf8(&self.s[from..self.i]).ok())
            .flatten()
    }

    fn value(&mut self, depth: u32) -> Option<Value> {
        if depth > 64 {
            return None;
        }
        self.ws();
        match *self.s.get(self.i)? {
            b'{' => {
                self.i += 1;
                let mut o = Map::new();
                if self.eat(b'}') {
                    return Some(Value::Object(o));
                }
                loop {
                    self.ws();
                    let key = match self.s.get(self.i)? {
                        q @ (b'"' | b'\'') => self.quoted(*q)?,
                        _ => self.bare()?.to_owned(),
                    };
                    if !self.eat(b':') {
                        return None;
                    }
                    o.insert(key, self.value(depth + 1)?);
                    if self.eat(b'}') {
                        return Some(Value::Object(o));
                    }
                    if !self.eat(b',') {
                        return None;
                    }
                }
            }
            b'[' => {
                self.i += 1;
                // `[I;1,2]`, `[B;1b]`, `[L;1l]`: a typed array is a list.
                self.ws();
                if self.s.get(self.i + 1) == Some(&b';') && b"BIL".contains(&self.s[self.i]) {
                    self.i += 2;
                }
                let mut a = Vec::new();
                if self.eat(b']') {
                    return Some(Value::Array(a));
                }
                loop {
                    a.push(self.value(depth + 1)?);
                    if self.eat(b']') {
                        return Some(Value::Array(a));
                    }
                    if !self.eat(b',') {
                        return None;
                    }
                }
            }
            q @ (b'"' | b'\'') => self.quoted(q).map(Value::String),
            _ => {
                let t = self.bare()?;
                Some(match t {
                    "true" => json!(true),
                    "false" => json!(false),
                    _ => number(t).unwrap_or_else(|| json!(t)),
                })
            }
        }
    }
}

/// `5`, `5b`, `5s`, `5L`, `1.5`, `1.5f`, `2d`.
fn number(t: &str) -> Option<Value> {
    let int = t.trim_end_matches(['b', 'B', 's', 'S', 'l', 'L']);
    if let Ok(n) = int.parse::<i64>() {
        return Some(json!(n));
    }
    let float = t.trim_end_matches(['f', 'F', 'd', 'D']);
    let float = float.parse::<f64>().ok()?;
    (t.ends_with(['f', 'F', 'd', 'D']) || t.contains('.')).then(|| json!(float))
}

/// JSON as SNBT, for a `set_custom_data` tag.
pub fn to_snbt(v: &Value) -> String {
    match v {
        Value::Object(o) => {
            let items: Vec<String> = o
                .iter()
                .map(|(k, v)| format!("{}:{}", Value::String(k.clone()), to_snbt(v)))
                .collect();
            format!("{{{}}}", items.join(","))
        }
        Value::Array(a) => format!("[{}]", a.iter().map(to_snbt).collect::<Vec<_>>().join(",")),
        v => v.to_string(),
    }
}

/// Keys of an item's NBT that vanilla reads, and the component that replaced each; the
/// ones not converted stay in `minecraft:custom_data`, which the game no longer reads for them.
const NOT_CONVERTED: [&str; 14] = [
    "BlockEntityTag",
    "EntityTag",
    "SkullOwner",
    "Fireworks",
    "Explosion",
    "CanPlaceOn",
    "CanDestroy",
    "ChargedProjectiles",
    "HideFlags",
    "CustomPotionEffects",
    "Decorations",
    "Effects",
    "BlockStateTag",
    "pages",
];

fn text_component(v: &Value) -> Value {
    match v {
        Value::String(s) => serde_json::from_str(s).unwrap_or_else(|_| v.clone()),
        v => v.clone(),
    }
}

/// An item's NBT tag as 1.20.5's data components, and the rest as `minecraft:custom_data`.
/// The components are in 1.20.5's shapes; later steps move them on.
pub fn nbt_components(tag: &Value, notes: &mut Notes) -> Map<String, Value> {
    let mut left = tag.as_object().cloned().unwrap_or_default();
    let mut out = Map::new();
    let mut put = |k: &str, v: Value| {
        out.insert(format!("minecraft:{k}"), v);
    };
    for (key, comp) in [
        ("Damage", "damage"),
        ("RepairCost", "repair_cost"),
        ("CustomModelData", "custom_model_data"),
    ] {
        if let Some(v) = left.remove(key) {
            put(comp, v);
        }
    }
    if left.remove("Unbreakable").is_some_and(|v| v != json!(0)) {
        put("unbreakable", json!({}));
    }
    for (key, comp) in [
        ("Enchantments", "enchantments"),
        ("StoredEnchantments", "stored_enchantments"),
    ] {
        if let Some(list) = left.remove(key) {
            let mut levels = Map::new();
            for e in list.as_array().into_iter().flatten() {
                if let Some(id) = e["id"].as_str() {
                    levels.insert(id.to_owned(), e["lvl"].clone());
                }
            }
            put(comp, json!({ "levels": levels }));
        }
    }
    if let Some(Value::Object(mut d)) = left.remove("display") {
        if let Some(v) = d.remove("Name") {
            put("custom_name", text_component(&v));
        }
        if let Some(Value::Array(l)) = d.remove("Lore") {
            put("lore", Value::Array(l.iter().map(text_component).collect()));
        }
        if let Some(v) = d.remove("color") {
            put("dyed_color", json!({ "rgb": v }));
        }
        if !d.is_empty() {
            notes.push(format!(
                "NBT display.{} kept in custom_data",
                d.keys().cloned().collect::<Vec<_>>().join(", display.")
            ));
            left.insert("display".into(), Value::Object(d));
        }
    }
    if let Some(Value::String(p)) = left.remove("Potion") {
        put("potion_contents", json!({ "potion": p }));
    }
    if let Some(Value::Array(list)) = left.remove("AttributeModifiers") {
        let ops = ["add_value", "add_multiplied_base", "add_multiplied_total"];
        let modifiers: Vec<Value> = list
            .iter()
            .map(|m| {
                let op = m["Operation"].as_u64().unwrap_or(0) as usize;
                json!({
                    "type": m["AttributeName"],
                    "slot": m["Slot"].as_str().unwrap_or("any"),
                    "name": m["Name"],
                    "amount": m["Amount"],
                    "operation": ops.get(op).copied().unwrap_or("add_value"),
                })
            })
            .collect();
        put("attribute_modifiers", json!({ "modifiers": modifiers }));
    }
    if let Some(v) = left.remove("Trim") {
        put("trim", v);
    }
    for key in NOT_CONVERTED {
        if left.contains_key(key) {
            notes.push(format!(
                "NBT {key} kept in custom_data, which vanilla no longer reads"
            ));
        }
    }
    if !left.is_empty() {
        out.insert("minecraft:custom_data".into(), Value::Object(left));
    }
    out
}

/// A `nbt` field (SNBT text, or an object) as a tag; `None` when the text does not parse.
fn tag_of(v: &Value) -> Option<Value> {
    match v {
        Value::String(s) => parse_snbt(s),
        Value::Object(_) => Some(v.clone()),
        _ => None,
    }
}

// ---- 1.20.5: item components ------------------------------------------------------------

fn attribute_operation(v: &mut Value) {
    if let Value::String(s) = v {
        *s = match s.as_str() {
            "addition" => "add_value",
            "multiply_base" => "add_multiplied_base",
            "multiply_total" => "add_multiplied_total",
            other => other,
        }
        .to_owned();
    }
}

/// `{"item": id, "nbt": tag, "count": n}` as `{"id": id, "components": {...}, "count": n}`.
fn stack_1_20_5(o: &mut Map<String, Value>, notes: &mut Notes) {
    if let Some(item) = o.remove("item")
        && !o.contains_key("id")
    {
        o.insert("id".into(), item);
    }
    if let Some(nbt) = o.remove("nbt") {
        match tag_of(&nbt) {
            Some(tag) => {
                let mut c = nbt_components(&tag, notes);
                if let Some(Value::Object(old)) = o.remove("components") {
                    c.extend(old);
                }
                o.insert("components".into(), Value::Object(c));
            }
            None => notes.push("item NBT that does not parse, dropped".into()),
        }
    }
}

/// The fields that make an object a 1.20.1 item predicate.
fn old_item_predicate(o: &Map<String, Value>) -> bool {
    ["tag", "nbt", "potion", "durability", "stored_enchantments"]
        .iter()
        .any(|k| o.contains_key(*k))
        || o.get("enchantments").is_some_and(Value::is_array)
}

/// A 1.20.1 item predicate as 1.20.5's: `tag` and `items` are `items`, the rest sub-predicates
/// (`predicates`) and exact component values (`components`).
fn item_predicate_1_20_5(o: &mut Map<String, Value>, notes: &mut Notes) {
    if !old_item_predicate(o) {
        return;
    }
    if let Some(Value::String(t)) = o.remove("tag") {
        o.insert("items".into(), json!(format!("#{t}")));
    }
    let mut predicates = Map::new();
    let mut components = Map::new();
    if let Some(d) = o.remove("durability") {
        predicates.insert("minecraft:damage".into(), json!({ "durability": d }));
    }
    for (key, name) in [
        ("enchantments", "minecraft:enchantments"),
        ("stored_enchantments", "minecraft:stored_enchantments"),
    ] {
        if let Some(Value::Array(list)) = o.remove(key) {
            let list: Vec<Value> = list
                .into_iter()
                .map(|mut e| {
                    if let Some(x) = e.as_object_mut().and_then(|e| e.remove("enchantment")) {
                        e["enchantments"] = x;
                    }
                    e
                })
                .collect();
            predicates.insert(name.into(), Value::Array(list));
        }
    }
    if let Some(p) = o.remove("potion") {
        components.insert("minecraft:potion_contents".into(), json!({ "potion": p }));
    }
    if let Some(nbt) = o.remove("nbt") {
        match tag_of(&nbt) {
            Some(tag) => {
                components.insert("minecraft:custom_data".into(), tag);
            }
            None => notes.push("item predicate NBT that does not parse, dropped".into()),
        }
    }
    for (key, map) in [("predicates", predicates), ("components", components)] {
        if !map.is_empty() {
            let merged = o.entry(key).or_insert_with(|| json!({}));
            if let Some(m) = merged.as_object_mut() {
                m.extend(map);
            }
        }
    }
}

/// Keys that hold an item predicate in triggers, entity equipment and `match_tool`.
const ITEM_KEYS: [&str; 7] = [
    "item", "tool", "mainhand", "offhand", "head", "chest", "feet",
];

fn step_1_20_5(kind: Kind, v: &mut Value, notes: &mut Notes) {
    if kind == Kind::Recipe {
        recipe_1_20_5(v, notes);
    }
    if kind != Kind::Loot {
        return;
    }
    walk(v, &mut |x| {
        if let Value::Array(list) = x {
            // `set_nbt` becomes `set_components` and `set_custom_data`.
            let mut out = Vec::with_capacity(list.len());
            for f in std::mem::take(list) {
                if strip(f["function"].as_str().unwrap_or("")) == "set_nbt" {
                    out.extend(set_nbt(f, notes));
                } else {
                    out.push(f);
                }
            }
            *list = out;
            // `items` of `inventory_changed`: a list of item predicates.
        }
        let Some(o) = x.as_object_mut() else {
            return;
        };
        match strip(o.get("function").and_then(Value::as_str).unwrap_or("")) {
            "copy_nbt" => {
                o.insert("function".into(), json!("minecraft:copy_custom_data"));
            }
            "set_attributes" => {
                for m in o
                    .get_mut("modifiers")
                    .and_then(Value::as_array_mut)
                    .into_iter()
                    .flatten()
                {
                    if let Some(op) = m.get_mut("operation") {
                        attribute_operation(op);
                    }
                }
            }
            _ => {}
        }
        // A nested loot table entry named its table `name`.
        if o.get("type").and_then(Value::as_str).map(strip) == Some("loot_table")
            && !o.contains_key("value")
            && let Some(name) = o.remove("name")
        {
            o.insert("value".into(), name);
        }
        // A trigger's `display.icon`.
        if let Some(Value::Object(icon)) = o.get_mut("icon") {
            stack_1_20_5(icon, notes);
        }
        for key in ITEM_KEYS {
            if let Some(Value::Object(p)) = o.get_mut(key) {
                item_predicate_1_20_5(p, notes);
            }
        }
        // `match_tool`'s `predicate`.
        let tool = matches!(
            o.get("condition")
                .or(o.get("type"))
                .and_then(Value::as_str)
                .map(strip),
            Some("match_tool")
        );
        if tool && let Some(Value::Object(p)) = o.get_mut("predicate") {
            item_predicate_1_20_5(p, notes);
        }
        if let Some(Value::Array(items)) = o.get_mut("items") {
            for p in items.iter_mut().filter_map(Value::as_object_mut) {
                item_predicate_1_20_5(p, notes);
            }
        }
    });
}

/// A `set_nbt` function as the two that replaced it.
fn set_nbt(f: Value, notes: &mut Notes) -> Vec<Value> {
    let Value::Object(mut o) = f else {
        return vec![f];
    };
    o.remove("function");
    let tag = o.remove("tag");
    let Some(parsed) = tag.as_ref().and_then(tag_of) else {
        notes.push("set_nbt whose tag does not parse, kept as set_custom_data".into());
        let mut custom = o;
        custom.insert("function".into(), json!("minecraft:set_custom_data"));
        custom.extend(tag.map(|t| ("tag".to_owned(), t)));
        return vec![Value::Object(custom)];
    };
    let mut components = nbt_components(&parsed, notes);
    let custom = components.remove("minecraft:custom_data");
    let mut out = Vec::new();
    let with = |function: &str, o: &Map<String, Value>| {
        let mut f = o.clone();
        f.insert("function".into(), json!(function));
        f
    };
    if !components.is_empty() {
        let mut f = with("minecraft:set_components", &o);
        f.insert("components".into(), Value::Object(components));
        out.push(Value::Object(f));
    }
    if let Some(c) = custom {
        let mut f = with("minecraft:set_custom_data", &o);
        f.insert("tag".into(), json!(to_snbt(&c)));
        out.push(Value::Object(f));
    }
    out
}

/// Recipe results and ingredients as 1.20.5 reads them.
fn recipe_1_20_5(v: &mut Value, notes: &mut Notes) {
    let kind = v["type"].as_str().map(strip).unwrap_or("").to_owned();
    let Some(o) = v.as_object_mut() else {
        return;
    };
    // Cooking and stonecutting recipes gave their result as a bare id.
    if let Some(Value::String(id)) = o.get("result").cloned()
        && [
            "smelting",
            "blasting",
            "smoking",
            "campfire_cooking",
            "stonecutting",
        ]
        .contains(&kind.as_str())
    {
        let mut stack = json!({ "id": id });
        if let Some(count) = o.remove("count") {
            stack["count"] = count;
        }
        o.insert("result".into(), stack);
    }
    if let Some(Value::Object(r)) = o.get_mut("result") {
        stack_1_20_5(r, notes);
    }
}

// ---- 1.21 -------------------------------------------------------------------------------

/// `name` as the resource location 1.21's datafixer makes of it (`minecraft:` and the name
/// with anything outside `[a-z0-9_.-]` made `_`).
fn modifier_id(name: &str) -> String {
    let path: String = name
        .to_lowercase()
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || "_.-".contains(c) {
                c
            } else {
                '_'
            }
        })
        .collect();
    format!("minecraft:{path}")
}

fn step_1_21(_kind: Kind, v: &mut Value, notes: &mut Notes) {
    walk(v, &mut |x| {
        let Some(o) = x.as_object_mut() else {
            return;
        };
        // Entity targets: killer became attacker.
        for key in ["entity", "source"] {
            if let Some(Value::String(t)) = o.get_mut(key) {
                *t = match t.as_str() {
                    "killer" => "attacker",
                    "direct_killer" => "direct_attacker",
                    "killer_player" => "attacking_player",
                    other => other,
                }
                .to_owned();
            }
        }
        // Attribute modifiers are keyed by a resource location, not a UUID and a name.
        if o.contains_key("amount") && o.contains_key("operation") && !o.contains_key("id") {
            if let Some(name) = o.remove("name") {
                o.insert(
                    "id".into(),
                    json!(modifier_id(name.as_str().unwrap_or("modifier"))),
                );
            }
            o.remove("uuid");
        }
        match o
            .get("function")
            .or(o.get("condition"))
            .and_then(Value::as_str)
            .map(strip)
        {
            Some("enchant_randomly") => {
                if let Some(e) = o.remove("enchantments") {
                    o.insert("options".into(), e);
                }
            }
            Some("looting_enchant") => {
                let mut f = Map::new();
                f.insert(
                    "function".into(),
                    json!("minecraft:enchanted_count_increase"),
                );
                f.insert("enchantment".into(), json!("minecraft:looting"));
                for k in ["count", "limit", "conditions"] {
                    if let Some(c) = o.remove(k) {
                        f.insert(k.into(), c);
                    }
                }
                *o = f;
            }
            Some("random_chance_with_looting") => {
                let chance = o.get("chance").and_then(Value::as_f64).unwrap_or(0.0);
                let per = o
                    .get("looting_multiplier")
                    .and_then(Value::as_f64)
                    .unwrap_or(0.0);
                let key = if o.contains_key("condition") {
                    "condition"
                } else {
                    "type"
                };
                *o = Map::from_iter([
                    (
                        key.to_owned(),
                        json!("minecraft:random_chance_with_enchanted_bonus"),
                    ),
                    ("unenchanted_chance".into(), json!(chance)),
                    (
                        "enchanted_chance".into(),
                        json!({"type": "minecraft:linear", "base": chance + per,
                            "per_level_above_first": per}),
                    ),
                    ("enchantment".into(), json!("minecraft:looting")),
                ]);
            }
            _ => {}
        }
    });
    let _ = notes;
}

// ---- 1.21.2 -----------------------------------------------------------------------------

/// 1.21.2 dropped the `generic.`, `player.` and `zombie.` prefixes of attribute ids.
fn attribute_name(id: &str) -> Option<String> {
    let (ns, path) = id.split_once(':').unwrap_or(("minecraft", id));
    if ns != "minecraft" {
        return None;
    }
    let short = if path == "horse.jump_strength" {
        "jump_strength"
    } else {
        path.strip_prefix("generic.")
            .or_else(|| path.strip_prefix("player."))
            .or_else(|| path.strip_prefix("zombie."))?
    };
    Some(format!("minecraft:{short}"))
}

fn step_1_21_2(_kind: Kind, v: &mut Value, _notes: &mut Notes) {
    walk(v, &mut |x| {
        let Some(o) = x.as_object_mut() else {
            return;
        };
        for key in ["attribute", "type"] {
            // `type` is an attribute only in a modifier.
            let modifier = key == "attribute" || o.contains_key("amount");
            if modifier
                && let Some(Value::String(a)) = o.get_mut(key)
                && let Some(new) = attribute_name(a)
            {
                *a = new;
            }
        }
        // `fire_resistant` is a damage resistance to the fire tag.
        if let Some(c) = o.get_mut("components").and_then(Value::as_object_mut)
            && c.remove("minecraft:fire_resistant").is_some()
        {
            c.insert(
                "minecraft:damage_resistant".into(),
                json!({ "types": "#minecraft:is_fire" }),
            );
        }
    });
}

// ---- 1.21.4 -----------------------------------------------------------------------------

fn step_1_21_4(_kind: Kind, v: &mut Value, _notes: &mut Notes) {
    walk(v, &mut |x| {
        if let Some(c) = x
            .get_mut("components")
            .and_then(Value::as_object_mut)
            .and_then(|c| c.get_mut("minecraft:custom_model_data"))
            && c.is_number()
        {
            *c = json!({ "floats": [c.clone()] });
        }
    });
}

// ---- 1.21.5 -----------------------------------------------------------------------------

/// Components that took `show_in_tooltip` before 1.21.5.
const TOOLTIP_FLAGS: [&str; 9] = [
    "minecraft:attribute_modifiers",
    "minecraft:can_break",
    "minecraft:can_place_on",
    "minecraft:dyed_color",
    "minecraft:enchantments",
    "minecraft:jukebox_playable",
    "minecraft:stored_enchantments",
    "minecraft:trim",
    "minecraft:unbreakable",
];

fn step_1_21_5(_kind: Kind, v: &mut Value, notes: &mut Notes) {
    walk(v, &mut |x| {
        let Some(c) = x.get_mut("components").and_then(Value::as_object_mut) else {
            return;
        };
        let mut hidden = Vec::new();
        for (name, value) in c.iter_mut() {
            if !TOOLTIP_FLAGS.contains(&name.as_str()) {
                continue;
            }
            let shown = value
                .as_object_mut()
                .and_then(|o| o.remove("show_in_tooltip"));
            if shown == Some(json!(false)) {
                hidden.push(json!(name));
            }
            match name.as_str() {
                "minecraft:enchantments" | "minecraft:stored_enchantments" => {
                    if let Some(levels) = value.get("levels").cloned() {
                        *value = levels;
                    }
                }
                "minecraft:dyed_color" => {
                    if let Some(rgb) = value.get("rgb").cloned() {
                        *value = rgb;
                    }
                }
                "minecraft:jukebox_playable" => {
                    if let Some(song) = value.get("song").cloned() {
                        *value = song;
                    }
                }
                "minecraft:attribute_modifiers" => {
                    if let Some(list) = value.get("modifiers").cloned() {
                        *value = list;
                    }
                }
                _ => {}
            }
        }
        if !hidden.is_empty() {
            c.insert(
                "minecraft:tooltip_display".into(),
                json!({ "hidden_components": hidden }),
            );
        }
        if c.contains_key("minecraft:food")
            && ["eat_seconds", "effects", "using_converts_to"]
                .iter()
                .any(|k| c["minecraft:food"].get(*k).is_some())
        {
            notes.push("minecraft:food with eat_seconds, effects or using_converts_to (1.21.2's consumable) not converted".into());
        }
    });
}

// ---- Forge to NeoForge -------------------------------------------------------------------

/// Forge's convention tags (`forge:ingots/iron`) as NeoForge's `c:` ones (NeoForge 1.21),
/// the first path segment renamed where `c:` names it differently.
const CONVENTION: [(&str, &str); 13] = [
    ("stone", "stones"),
    ("cobblestone", "cobblestones"),
    ("sand", "sands"),
    ("gravel", "gravels"),
    ("netherrack", "netherracks"),
    ("obsidian", "obsidians"),
    ("glass", "glass_blocks"),
    ("gunpowder", "gunpowders"),
    ("leather", "leathers"),
    ("string", "strings"),
    ("slimeballs", "slime_balls"),
    ("sandstone", "sandstone_blocks"),
    ("bookshelves", "bookshelves"),
];

/// `forge:glass/colorless` as `c:glass_blocks/colorless`; other namespaces as they are.
pub fn convention_tag(id: &str) -> Option<String> {
    let path = id.strip_prefix("forge:")?;
    let (first, rest) = path.split_once('/').map_or((path, ""), |(a, b)| (a, b));
    let first = CONVENTION
        .iter()
        .find(|(old, _)| *old == first)
        .map_or(first, |(_, new)| new);
    Some(if rest.is_empty() {
        format!("c:{first}")
    } else {
        format!("c:{first}/{rest}")
    })
}

/// `data/forge/tags/item/ingots.json` as `data/c/tags/item/ingots.json` (a tag file in
/// Forge's namespace adds to the convention tag).
pub fn forge_path(name: &str) -> Option<String> {
    let rest = name.strip_prefix("data/forge/tags/")?;
    let (kind, file) = rest.split_once('/')?;
    let new = convention_tag(&format!("forge:{}", file.strip_suffix(".json")?))?;
    Some(format!(
        "data/c/tags/{kind}/{}.json",
        new.strip_prefix("c:").unwrap_or(&new)
    ))
}

/// Forge's types that NeoForge kept under its own namespace.
const FORGE_TYPES: [&str; 12] = [
    "mod_loaded",
    "not",
    "and",
    "or",
    "true",
    "false",
    "item_exists",
    "tag_empty",
    "intersection",
    "difference",
    "compound",
    "any",
];

fn forge_condition(c: &mut Value) {
    walk(c, &mut |x| {
        if let Some(Value::String(t)) = x.get_mut("type")
            && let Some(name) = t.strip_prefix("forge:")
            && FORGE_TYPES.contains(&name)
        {
            *t = format!("neoforge:{name}");
        }
    });
}

/// A Forge model file's `loader` and `forge_data` as NeoForge's.
pub fn forge_model(m: &mut Value) -> bool {
    let mut changed = false;
    walk(m, &mut |x| {
        let Some(o) = x.as_object_mut() else {
            return;
        };
        if let Some(Value::String(l)) = o.get_mut("loader")
            && let Some(rest) = l.strip_prefix("forge:")
        {
            *l = format!("neoforge:{rest}");
            changed = true;
        }
        if let Some(d) = o.remove("forge_data") {
            o.insert("neoforge_data".into(), d);
            changed = true;
        }
    });
    changed
}

/// A Forge data file as NeoForge reads it: `conditions` are `neoforge:conditions`, convention
/// tags are `c:`, Forge's ingredient types are NeoForge's (an NBT ingredient is a components one).
pub fn forge_to_neoforge(kind: Kind, v: &mut Value, notes: &mut Notes) {
    if kind == Kind::Recipe
        && let Some(o) = v.as_object_mut()
    {
        // Forge 1.20.1 wrote `conditions`; a Forge or NeoForge pack of 1.20.2 or later `forge:conditions`.
        let list = ["forge:conditions", "conditions"].iter().find_map(|k| {
            let l = o.get(*k)?.as_array()?;
            l.iter().all(|c| c["type"].is_string()).then_some(*k)
        });
        if let Some(key) = list {
            let mut conditions = o.remove(key).unwrap_or_default();
            forge_condition(&mut conditions);
            o.insert("neoforge:conditions".into(), conditions);
        }
    } else if let Some(o) = v.as_object_mut() {
        // Advancements and loot tables name them the same way at their top.
        for key in ["forge:conditions", "conditions"] {
            let forge = o
                .get(key)
                .and_then(Value::as_array)
                .is_some_and(|l| !l.is_empty() && l.iter().all(|c| c["type"].is_string()));
            if forge {
                let mut conditions = o.remove(key).unwrap_or_default();
                forge_condition(&mut conditions);
                o.insert("neoforge:conditions".into(), conditions);
            }
        }
    }
    walk(v, &mut |x| match x {
        Value::String(s) => {
            if let Some(tag) = s.strip_prefix('#').and_then(convention_tag) {
                *s = format!("#{tag}");
            }
        }
        Value::Object(o) => {
            for key in ["tag", "tags"] {
                if let Some(Value::String(t)) = o.get_mut(key)
                    && let Some(new) = convention_tag(t)
                {
                    *t = new;
                }
            }
            let kind = o
                .get("type")
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_owned();
            if matches!(kind.as_str(), "forge:nbt" | "forge:partial_nbt") {
                let items = o.remove("item").or_else(|| o.remove("items"));
                let tag = o.remove("nbt").as_ref().and_then(tag_of);
                *x = json!({"type": "neoforge:components", "strict": kind == "forge:nbt"});
                if let Some(i) = items {
                    x["items"] = i;
                }
                match tag {
                    Some(t) => x["components"] = Value::Object(nbt_components(&t, notes)),
                    None => notes.push("a forge:nbt ingredient whose NBT does not parse".into()),
                }
            } else if let Some(name) = kind.strip_prefix("forge:") {
                if FORGE_TYPES.contains(&name) {
                    o.insert("type".into(), json!(format!("neoforge:{name}")));
                } else {
                    notes.push(format!("type {kind} has no NeoForge counterpart known"));
                }
            }
        }
        _ => {}
    });
}

// ---- 1.21.4 item model definitions ------------------------------------------------------

/// The `assets/<ns>/items/<name>.json` definition of the item model `model` (1.20.1 JSON, with
/// `overrides`): `custom_model_data` overrides become a `range_dispatch`; other predicates are
/// left out and said in `notes`.
pub fn item_definition(ns: &str, name: &str, model: &Value, notes: &mut Notes) -> Value {
    let plain = |m: &str| json!({"type": "minecraft:model", "model": m});
    let base = plain(&format!("{ns}:item/{name}"));
    let mut entries = Vec::new();
    for o in model["overrides"].as_array().into_iter().flatten() {
        let predicate = o["predicate"].as_object();
        let cmd = predicate
            .and_then(|p| p.get("custom_model_data"))
            .and_then(Value::as_f64);
        let others: Vec<&str> = predicate
            .into_iter()
            .flatten()
            .map(|(k, _)| k.as_str())
            .filter(|k| *k != "custom_model_data")
            .collect();
        if !others.is_empty() {
            notes.push(format!(
                "item model override on {} not converted to an item definition",
                others.join(", ")
            ));
        }
        if let (Some(c), Some(target)) = (cmd, o["model"].as_str())
            && others.is_empty()
        {
            entries.push(json!({"threshold": c, "model": plain(target)}));
        }
    }
    if entries.is_empty() {
        return json!({ "model": base });
    }
    json!({"model": {"type": "minecraft:range_dispatch", "property": "minecraft:custom_model_data",
        "index": 0, "fallback": base, "entries": entries}})
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(kind: Kind, mut v: Value, from: Mc, forge: bool) -> (Value, Notes) {
        let mut notes = Vec::new();
        upgrade(kind, &mut v, from, forge, &mut notes);
        (v, notes)
    }

    const V1_20_1: Mc = Mc(1, 20, 1);

    #[test]
    fn snbt_reads_compounds_lists_and_suffixes() {
        let v = parse_snbt(
            r#"{Damage:5,Unbreakable:1b,display:{Name:'{"text":"A \'b\'"}',color:255},list:[1,2L,3.5f],arr:[I;1,2],ok:true,"q k":"v"}"#,
        )
        .unwrap();
        assert_eq!(v["Damage"], 5);
        assert_eq!(v["Unbreakable"], 1);
        assert_eq!(v["display"]["Name"], r#"{"text":"A 'b'"}"#);
        assert_eq!(v["list"], json!([1, 2, 3.5]));
        assert_eq!(v["arr"], json!([1, 2]));
        assert_eq!(v["ok"], true);
        assert_eq!(v["q k"], "v");
        assert!(parse_snbt("{a:").is_none());
        assert!(parse_snbt("{a:1} x").is_none());
        let again = parse_snbt(&to_snbt(&v)).unwrap();
        assert_eq!(again, v);
    }

    #[test]
    fn steps_run_in_order_after_the_source_release() {
        assert_eq!(steps_after(V1_20_1).len(), 5);
        assert_eq!(steps_after(Mc(1, 21, 1)).len(), 3);
        assert!(steps_after(Mc(26, 3, 0)).is_empty());
        let order: Vec<Mc> = STEPS.iter().map(|s| s.since).collect();
        assert!(order.windows(2).all(|w| w[0] < w[1]));
    }

    #[test]
    fn recipe_results_get_id_and_components() {
        let r = json!({"type": "minecraft:crafting_shaped",
            "result": {"item": "example:sword", "count": 2,
                "nbt": "{Damage:3,Enchantments:[{id:\"minecraft:sharpness\",lvl:2s}],display:{Name:'{\"text\":\"Hi\"}'},Other:7}"}});
        let (v, notes) = run(Kind::Recipe, r, V1_20_1, false);
        let result = &v["result"];
        assert_eq!(result["id"], "example:sword");
        assert_eq!(result["count"], 2);
        assert!(result.get("item").is_none() && result.get("nbt").is_none());
        let c = &result["components"];
        assert_eq!(c["minecraft:damage"], 3);
        // Chained to 1.21.5's shapes.
        assert_eq!(
            c["minecraft:enchantments"],
            json!({"minecraft:sharpness": 2})
        );
        assert_eq!(c["minecraft:custom_name"], json!({"text": "Hi"}));
        assert_eq!(c["minecraft:custom_data"], json!({"Other": 7}));
        assert!(notes.is_empty(), "{notes:?}");
    }

    #[test]
    fn cooking_and_stonecutting_results_become_stacks() {
        let (smelt, _) = run(
            Kind::Recipe,
            json!({"type": "minecraft:smelting", "ingredient": {"item": "a:b"}, "result": "a:c"}),
            V1_20_1,
            false,
        );
        assert_eq!(smelt["result"], json!({"id": "a:c"}));
        let (cut, _) = run(
            Kind::Recipe,
            json!({"type": "minecraft:stonecutting", "result": "a:c", "count": 2}),
            V1_20_1,
            false,
        );
        assert_eq!(cut["result"], json!({"id": "a:c", "count": 2}));
        // Already 1.21: untouched.
        let new = json!({"type": "minecraft:smelting", "result": {"id": "a:c"}});
        assert_eq!(run(Kind::Recipe, new.clone(), Mc(1, 21, 1), false).0, new);
    }

    #[test]
    fn loot_set_nbt_and_copy_nbt_are_components() {
        let t = json!({"pools": [{"rolls": 1, "entries": [{"type": "minecraft:item", "name": "a:b",
            "functions": [
              {"function": "minecraft:set_nbt", "tag": "{Damage:4,Extra:{x:1}}",
               "conditions": [{"condition": "minecraft:survives_explosion"}]},
              {"function": "minecraft:copy_nbt", "source": "block_entity", "ops": []},
              {"function": "minecraft:set_count", "count": 2}]}]}]});
        let (v, notes) = run(Kind::Loot, t, V1_20_1, false);
        let f = &v["pools"][0]["entries"][0]["functions"];
        assert_eq!(f.as_array().unwrap().len(), 4);
        assert_eq!(f[0]["function"], "minecraft:set_components");
        assert_eq!(f[0]["components"]["minecraft:damage"], 4);
        assert_eq!(
            f[0]["conditions"][0]["condition"],
            "minecraft:survives_explosion"
        );
        assert_eq!(f[1]["function"], "minecraft:set_custom_data");
        assert_eq!(f[1]["tag"], "{\"Extra\":{\"x\":1}}");
        assert_eq!(f[2]["function"], "minecraft:copy_custom_data");
        assert!(notes.is_empty());
    }

    #[test]
    fn nested_loot_table_entries_name_value() {
        let t = json!({"pools": [{"entries": [{"type": "minecraft:loot_table", "name": "a:b"}]}]});
        let (v, _) = run(Kind::Loot, t, V1_20_1, false);
        assert_eq!(v["pools"][0]["entries"][0]["value"], "a:b");
    }

    #[test]
    fn advancement_item_predicates_become_components_and_predicates() {
        let a = json!({"display": {"icon": {"item": "a:b", "nbt": "{CustomModelData:3}"}},
            "criteria": {"c": {"trigger": "minecraft:inventory_changed", "conditions": {"items": [
                {"items": ["a:b"], "nbt": "{Tier:2}", "count": {"min": 1}},
                {"tag": "minecraft:planks", "durability": {"max": 5},
                 "enchantments": [{"enchantment": "minecraft:sweeping", "levels": {"min": 1}}]},
                {"potion": "minecraft:swiftness"}]}}}});
        let (v, notes) = run(Kind::Loot, a, V1_20_1, false);
        let icon = &v["display"]["icon"];
        assert_eq!(icon["id"], "a:b");
        assert_eq!(
            icon["components"]["minecraft:custom_model_data"],
            json!({"floats": [3]})
        );
        let items = &v["criteria"]["c"]["conditions"]["items"];
        assert_eq!(items[0]["items"], json!(["a:b"]));
        assert_eq!(
            items[0]["components"]["minecraft:custom_data"],
            json!({"Tier": 2})
        );
        assert_eq!(items[0]["count"], json!({"min": 1}));
        assert_eq!(items[1]["items"], "#minecraft:planks");
        assert_eq!(
            items[1]["predicates"]["minecraft:damage"],
            json!({"durability": {"max": 5}})
        );
        assert_eq!(
            items[1]["predicates"]["minecraft:enchantments"],
            json!([{"enchantments": "minecraft:sweeping_edge", "levels": {"min": 1}}])
        );
        assert_eq!(
            items[2]["components"]["minecraft:potion_contents"],
            json!({"potion": "minecraft:swiftness"})
        );
        assert!(notes.is_empty());
    }

    #[test]
    fn match_tool_and_equipment_predicates_convert() {
        let c = json!({"condition": "minecraft:match_tool", "predicate": {"tag": "a:picks"}});
        let (v, _) = run(Kind::Loot, c, V1_20_1, false);
        assert_eq!(v["predicate"], json!({"items": "#a:picks"}));
        let e = json!({"condition": "minecraft:entity_properties", "entity": "killer",
            "predicate": {"equipment": {"mainhand": {"nbt": "{A:1}"}}}});
        let (v, _) = run(Kind::Loot, e, V1_20_1, false);
        assert_eq!(v["entity"], "attacker");
        assert_eq!(
            v["predicate"]["equipment"]["mainhand"]["components"]["minecraft:custom_data"],
            json!({"A": 1})
        );
    }

    #[test]
    fn nbt_that_vanilla_reads_is_listed() {
        let r = json!({"type": "minecraft:crafting_shapeless",
            "result": {"item": "a:b", "nbt": "{BlockEntityTag:{x:1},HideFlags:2}"}});
        let (v, notes) = run(Kind::Recipe, r, V1_20_1, false);
        assert_eq!(notes.len(), 2, "{notes:?}");
        assert!(notes[0].contains("BlockEntityTag"));
        assert_eq!(
            v["result"]["components"]["minecraft:custom_data"]["HideFlags"],
            2
        );
        let (_, notes) = run(
            Kind::Recipe,
            json!({"type": "minecraft:crafting_shapeless", "result": {"item": "a:b", "nbt": "{oops"}}),
            V1_20_1,
            false,
        );
        assert_eq!(notes, ["item NBT that does not parse, dropped"]);
    }

    #[test]
    fn renamed_ids_follow_their_release() {
        let t = json!({"a": "minecraft:grass", "b": "#minecraft:grass", "c": {"minecraft:sweeping": 3}});
        let (v, _) = run(Kind::Loot, t.clone(), V1_20_1, false);
        assert_eq!(v["a"], "minecraft:short_grass");
        assert_eq!(v["b"], "#minecraft:short_grass");
        assert_eq!(v["c"], json!({"minecraft:sweeping_edge": 3}));
        // A 1.20.5 jar already says short_grass and sweeping_edge: only what came later applies.
        let (v, _) = run(Kind::Loot, t, Mc(1, 20, 5), false);
        assert_eq!(v["a"], "minecraft:grass");
    }

    #[test]
    fn step_1_21_makes_attribute_ids_and_loot_conditions() {
        let f = json!({"function": "minecraft:set_attributes", "modifiers": [
            {"name": "Tool Modifier", "attribute": "minecraft:generic.attack_damage",
             "operation": "addition", "amount": 2, "uuid": "x", "slot": "mainhand"}]});
        let (v, _) = run(Kind::Loot, f, V1_20_1, false);
        let m = &v["modifiers"][0];
        assert_eq!(m["id"], "minecraft:tool_modifier");
        assert_eq!(m["operation"], "add_value");
        assert!(m.get("uuid").is_none() && m.get("name").is_none());
        // Chained: 1.21.2 dropped the prefix.
        assert_eq!(m["attribute"], "minecraft:attack_damage");
        let (v, _) = run(
            Kind::Loot,
            json!({"function": "minecraft:enchant_randomly", "enchantments": ["a:b"]}),
            V1_20_1,
            false,
        );
        assert_eq!(v["options"], json!(["a:b"]));
        let (v, _) = run(
            Kind::Loot,
            json!({"condition": "minecraft:random_chance_with_looting", "chance": 0.25,
                "looting_multiplier": 0.0625}),
            V1_20_1,
            false,
        );
        assert_eq!(
            v["condition"],
            "minecraft:random_chance_with_enchanted_bonus"
        );
        assert_eq!(v["unenchanted_chance"], 0.25);
        assert_eq!(v["enchanted_chance"]["base"], 0.3125);
        assert_eq!(v["enchantment"], "minecraft:looting");
        let (v, _) = run(
            Kind::Loot,
            json!({"function": "minecraft:looting_enchant", "count": {"min": 0, "max": 1}, "limit": 3}),
            V1_20_1,
            false,
        );
        assert_eq!(v["function"], "minecraft:enchanted_count_increase");
        assert_eq!(v["enchantment"], "minecraft:looting");
        assert_eq!(v["limit"], 3);
    }

    #[test]
    fn step_1_21_2_renames_attributes_and_fire_resistance() {
        for (old, new) in [
            ("minecraft:generic.max_health", "minecraft:max_health"),
            (
                "minecraft:player.block_break_speed",
                "minecraft:block_break_speed",
            ),
            (
                "minecraft:zombie.spawn_reinforcements",
                "minecraft:spawn_reinforcements",
            ),
            ("minecraft:horse.jump_strength", "minecraft:jump_strength"),
            ("generic.armor", "minecraft:armor"),
        ] {
            assert_eq!(attribute_name(old).as_deref(), Some(new), "{old}");
        }
        assert_eq!(attribute_name("a:generic.x"), None);
        let (v, _) = run(
            Kind::Recipe,
            json!({"result": {"id": "a:b", "components": {"minecraft:fire_resistant": {}}}}),
            Mc(1, 21, 1),
            false,
        );
        assert_eq!(
            v["result"]["components"]["minecraft:damage_resistant"],
            json!({"types": "#minecraft:is_fire"})
        );
    }

    #[test]
    fn step_1_21_4_and_1_21_5_reshape_components() {
        let r = json!({"result": {"id": "a:b", "components": {
            "minecraft:custom_model_data": 7,
            "minecraft:enchantments": {"levels": {"minecraft:sharpness": 1}, "show_in_tooltip": false},
            "minecraft:unbreakable": {"show_in_tooltip": false},
            "minecraft:dyed_color": {"rgb": 16711680, "show_in_tooltip": true},
            "minecraft:attribute_modifiers": {"modifiers": [{"type": "minecraft:armor"}]},
            "minecraft:food": {"nutrition": 1, "saturation": 1, "eat_seconds": 3}}}});
        let (v, notes) = run(Kind::Recipe, r.clone(), Mc(1, 21, 1), false);
        let c = &v["result"]["components"];
        assert_eq!(c["minecraft:custom_model_data"], json!({"floats": [7]}));
        assert_eq!(
            c["minecraft:enchantments"],
            json!({"minecraft:sharpness": 1})
        );
        assert_eq!(c["minecraft:unbreakable"], json!({}));
        assert_eq!(c["minecraft:dyed_color"], 16711680);
        assert_eq!(
            c["minecraft:attribute_modifiers"],
            json!([{"type": "minecraft:armor"}])
        );
        let hidden = c["minecraft:tooltip_display"]["hidden_components"]
            .as_array()
            .unwrap();
        assert_eq!(hidden.len(), 2);
        assert!(hidden.contains(&json!("minecraft:enchantments")));
        assert!(hidden.contains(&json!("minecraft:unbreakable")));
        assert_eq!(notes.len(), 1);
        // From 1.21.4 only 1.21.5's step runs.
        let (v, _) = run(Kind::Recipe, r, Mc(1, 21, 4), false);
        assert_eq!(v["result"]["components"]["minecraft:custom_model_data"], 7);
    }

    #[test]
    fn forge_conditions_tags_and_ingredient_types_become_neoforge_ones() {
        let r = json!({"type": "minecraft:crafting_shaped",
            "conditions": [{"type": "forge:and", "values": [
                {"type": "forge:mod_loaded", "modid": "x"},
                {"type": "forge:not", "value": {"type": "forge:tag_empty", "tag": "forge:ingots/tin"}}]}],
            "key": {"a": {"tag": "forge:glass/colorless"}, "b": {"type": "forge:nbt", "item": "a:b", "nbt": "{Tier:1}"},
                    "c": {"type": "forge:partial_nbt", "items": ["a:c"], "nbt": "{x:1}"}},
            "result": {"item": "a:d"}});
        let (v, notes) = run(Kind::Recipe, r, V1_20_1, true);
        assert!(v.get("conditions").is_none());
        let c = &v["neoforge:conditions"][0];
        assert_eq!(c["type"], "neoforge:and");
        assert_eq!(c["values"][0]["type"], "neoforge:mod_loaded");
        assert_eq!(c["values"][1]["value"]["type"], "neoforge:tag_empty");
        assert_eq!(c["values"][1]["value"]["tag"], "c:ingots/tin");
        assert_eq!(v["key"]["a"]["tag"], "c:glass_blocks/colorless");
        let b = &v["key"]["b"];
        assert_eq!(b["type"], "neoforge:components");
        assert_eq!(b["strict"], true);
        assert_eq!(b["items"], "a:b");
        assert_eq!(b["components"]["minecraft:custom_data"], json!({"Tier": 1}));
        assert_eq!(v["key"]["c"]["strict"], false);
        assert_eq!(v["result"]["id"], "a:d");
        assert!(notes.is_empty(), "{notes:?}");
        // An unknown forge: type is said.
        let (_, notes) = run(
            Kind::Recipe,
            json!({"type": "forge:made_up", "result": {"item": "a:b"}}),
            V1_20_1,
            true,
        );
        assert_eq!(
            notes,
            ["type forge:made_up has no NeoForge counterpart known"]
        );
        // Not a Forge jar: conditions are not touched.
        let plain = json!({"conditions": [{"type": "forge:mod_loaded", "modid": "x"}]});
        assert_eq!(run(Kind::Loot, plain.clone(), Mc(1, 21, 1), false).0, plain);
    }

    #[test]
    fn forge_tags_are_convention_tags() {
        assert_eq!(
            convention_tag("forge:ingots/iron").as_deref(),
            Some("c:ingots/iron")
        );
        assert_eq!(convention_tag("forge:stone").as_deref(), Some("c:stones"));
        assert_eq!(
            convention_tag("forge:sandstone/red").as_deref(),
            Some("c:sandstone_blocks/red")
        );
        assert_eq!(convention_tag("minecraft:logs"), None);
        assert_eq!(
            forge_path("data/forge/tags/item/ingots/tin.json").as_deref(),
            Some("data/c/tags/item/ingots/tin.json")
        );
        assert_eq!(
            forge_path("data/forge/tags/block/glass.json").as_deref(),
            Some("data/c/tags/block/glass_blocks.json")
        );
        assert_eq!(forge_path("data/minecraft/tags/item/a.json"), None);
        let tag = json!({"values": ["#forge:ingots/tin", "a:b"]});
        let (v, _) = run(Kind::Tag, tag, Mc(1, 21, 1), true);
        assert_eq!(v["values"], json!(["#c:ingots/tin", "a:b"]));
    }

    #[test]
    fn forge_models_use_neoforge_loaders() {
        let mut m =
            json!({"loader": "forge:obj", "forge_data": {"x": 1}, "parent": "item/generated"});
        assert!(forge_model(&mut m));
        assert_eq!(m["loader"], "neoforge:obj");
        assert_eq!(m["neoforge_data"], json!({"x": 1}));
        assert!(!forge_model(&mut m));
    }

    #[test]
    fn item_definitions_follow_custom_model_data_overrides() {
        let mut notes = Vec::new();
        let plain = item_definition(
            "m",
            "ruby",
            &json!({"parent": "item/generated"}),
            &mut notes,
        );
        assert_eq!(
            plain,
            json!({"model": {"type": "minecraft:model", "model": "m:item/ruby"}})
        );
        let model = json!({"overrides": [
            {"predicate": {"custom_model_data": 1}, "model": "m:item/ruby_1"},
            {"predicate": {"custom_model_data": 2}, "model": "m:item/ruby_2"},
            {"predicate": {"pull": 0.5}, "model": "m:item/ruby_pull"}]});
        let def = item_definition("m", "ruby", &model, &mut notes);
        let d = &def["model"];
        assert_eq!(d["type"], "minecraft:range_dispatch");
        assert_eq!(d["property"], "minecraft:custom_model_data");
        assert_eq!(d["fallback"]["model"], "m:item/ruby");
        assert_eq!(d["entries"][1]["threshold"], 2.0);
        assert_eq!(d["entries"][1]["model"]["model"], "m:item/ruby_2");
        assert_eq!(d["entries"].as_array().unwrap().len(), 2);
        assert_eq!(
            notes,
            ["item model override on pull not converted to an item definition"]
        );
    }

    #[test]
    fn kinds_by_folder() {
        assert_eq!(kind_of("recipe/a.json"), Some(Kind::Recipe));
        assert_eq!(kind_of("advancement/x/a.json"), Some(Kind::Loot));
        assert_eq!(kind_of("tags/item/a.json"), Some(Kind::Tag));
        assert_eq!(kind_of("worldgen/biome/a.json"), None);
    }
}
