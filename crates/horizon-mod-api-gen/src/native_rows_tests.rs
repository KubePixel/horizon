//! The `native` rows of docs/mod-api/mixin-targets.tsv, each as a real `[[native.mixin]]` row run through
//! the repository's own resolver and patcher: the target path resolves in the game source, the function
//! can be copied, and horizon-mixins (the pinned, patched tool the launcher runs) accepts the row's kind,
//! selector and bindings and rewrites the copy.
//!
//! `every_native_row_resolves_and_copies` needs no tool. `every_native_row_applies_with_the_pinned_tool`
//! runs the tool at `HORIZON_MIXINS_BIN` (see its doc).
use crate::functions::{index_of, key};
use crate::patch::{Extras, generate};
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

/// One row as a mod writes it, with what the patched copy must then show.
struct Row {
    /// The TSV's `class` and `member` columns, which name the Java target the row stands for.
    member: &'static str,
    target: &'static str,
    kind: &'static str,
    /// The rest of the `[[native.mixin]]` row: `cancellable`, `bindings`, `selector`, `require`.
    options: &'static str,
    helper: &'static str,
    /// Text the patched copy of the target holds once the helper is applied.
    shows: &'static [&'static str],
    /// One row per call site: `require` matches, each row its own `ordinal`.
    sites: u32,
}

const ROWS: &[Row] = &[
    Row {
        member: "renderSlot",
        target: "horizon_client::game::inventory_slots::Game<'_>::draw_slot_item",
        kind: "HEAD",
        options: "cancellable = true\nbindings = [{ name = \"slot\", ty = \"usize\", value = \"slot\" }]",
        helper: "fn hide_slot(slot: usize) -> ::core::ops::ControlFlow<()> {\n    if slot == usize::MAX {\n        return ::core::ops::ControlFlow::Break(());\n    }\n    ::core::ops::ControlFlow::Continue(())\n}",
        sites: 0,
        shows: &["usize::MAX", "ControlFlow::Break(())"],
    },
    Row {
        member: "locateStructure",
        target: "horizon_client::game::commands::Game<'_>::cmd_locate",
        kind: "HEAD",
        options: "cancellable = true\nbindings = [{ name = \"id\", ty = \"&str\", value = \"id\" }]",
        helper: "fn structures_found(id: &str) -> ::core::ops::ControlFlow<R<i32>> {\n    if id != \"locate.biome\" {\n        return ::core::ops::ControlFlow::Break(Ok(7));\n    }\n    ::core::ops::ControlFlow::Continue(())\n}",
        sites: 0,
        shows: &["Break(Ok(7))", "locate.biome"],
    },
    Row {
        member: "aboveGroundTickCount",
        target: "horizon_client_lib::lan::hub::moves::Hub::tick_floating",
        kind: "HEAD",
        options: "cancellable = true\nbindings = [{ name = \"hub\", ty = \"&mut Hub\", value = \"&mut *self\" }, { name = \"i\", ty = \"usize\", value = \"i\" }]",
        helper: "fn never_kick(hub: &mut Hub, i: usize) -> ::core::ops::ControlFlow<()> {\n    hub.guests.update(i, |guest| guest.above_ground_ticks = 0);\n    ::core::ops::ControlFlow::Break(())\n}",
        sites: 0,
        shows: &["above_ground_ticks = 0", "ControlFlow::Break(())"],
    },
    Row {
        member: "apply",
        target: "horizon_client_lib::crafting::Recipes::from_resolved",
        kind: "HEAD",
        options: "bindings = [{ name = \"sources\", ty = \"&ResolvedSources\", value = \"sources\" }]",
        helper: "fn count_recipes(sources: &ResolvedSources) {\n    let _ = sources.recipes.len();\n}",
        sites: 0,
        shows: &["sources.recipes.len()"],
    },
    Row {
        member: "isHovering",
        target: "horizon_client::game::inventory_slots::Game<'_>::slot_at",
        kind: "RETURN",
        options: "bindings = [{ name = \"hit\", ty = \"Option<usize>\", value = \"$value\" }]",
        helper: "fn first_slot_when_none(hit: Option<usize>) -> Option<usize> {\n    hit.or(Some(0))\n}",
        sites: 0,
        shows: &["hit.or(Some(0))"],
    },
    Row {
        member: "allMessages",
        target: "horizon_client_render::chat::Chat::push_message",
        kind: "HEAD",
        options: "cancellable = true\nbindings = [{ name = \"message\", ty = \"&Message\", value = \"&message\" }]",
        helper: "fn drop_empty(message: &Message) -> ::core::ops::ControlFlow<()> {\n    if message.content.plain().is_empty() {\n        return ::core::ops::ControlFlow::Break(());\n    }\n    ::core::ops::ControlFlow::Continue(())\n}",
        sites: 0,
        shows: &["content.plain().is_empty()"],
    },
    Row {
        member: "renderFlame",
        target: "horizon_client::game::Game<'_>::entity_geometry",
        kind: "WRAP_OPERATION",
        options: "selector = \"horizon_client::fire_render::flames\"\nrequire = 4\nbindings = [\n  { name = \"position\", ty = \"[f64; 3]\", value = \"$arg0\" },\n  { name = \"width\", ty = \"f32\", value = \"$arg1\" },\n  { name = \"height\", ty = \"f32\", value = \"$arg2\" },\n  { name = \"camera\", ty = \"::glam::DVec3\", value = \"$arg3\" },\n  { name = \"yaw\", ty = \"f32\", value = \"$arg4\" },\n  { name = \"sprites\", ty = \"&::std::collections::HashMap<String, ::horizon_client::hud::Rect>\", value = \"$arg5\" },\n  { name = \"light\", ty = \"u8\", value = \"$arg6\" },\n  { name = \"out\", ty = \"&mut Vec<::horizon_client::mesher::Vertex>\", value = \"$arg7\" },\n  { name = \"flames\", ty = \"impl FnOnce([f64; 3], f32, f32, ::glam::DVec3, f32, &::std::collections::HashMap<String, ::horizon_client::hud::Rect>, u8, &mut Vec<::horizon_client::mesher::Vertex>) -> ()\", value = \"$operation\" },\n]",
        helper: "fn smaller_flames(\n    position: [f64; 3],\n    width: f32,\n    height: f32,\n    camera: ::glam::DVec3,\n    yaw: f32,\n    sprites: &::std::collections::HashMap<String, ::horizon_client::hud::Rect>,\n    light: u8,\n    out: &mut Vec<::horizon_client::mesher::Vertex>,\n    flames: impl FnOnce([f64; 3], f32, f32, ::glam::DVec3, f32, &::std::collections::HashMap<String, ::horizon_client::hud::Rect>, u8, &mut Vec<::horizon_client::mesher::Vertex>) -> (),
) {\n    flames(position, width * 0.5, height * 0.5, camera, yaw, sprites, light, out)\n}",
        sites: 4,
        shows: &["width * 0.5"],
    },
    Row {
        member: "fillFromWorld",
        target: "horizon_client::game::structure_blocks::Game<'_>::template_from_world",
        kind: "RETURN",
        options: "bindings = [{ name = \"template\", ty = \"Tag\", value = \"$value\" }]",
        helper: "fn mark_template(template: Tag) -> Tag {\n    match template {\n        Tag::Compound(mut c) => {\n            c.insert(\"horizon_native\".into(), Tag::Byte(1));\n            Tag::Compound(c)\n        }\n        other => other,\n    }\n}",
        sites: 0,
        shows: &["horizon_native"],
    },
    Row {
        member: "destroyDelay",
        target: "horizon_client::game::hand::Game<'_>::tick_local_hand",
        kind: "HEAD",
        options: "bindings = [{ name = \"game\", ty = \"&mut Game<'_>\", value = \"&mut *self\" }]",
        helper: "fn no_break_delay(game: &mut Game<'_>) {\n    game.clicks.destroying.delay = 0;\n}",
        sites: 0,
        shows: &["destroying.delay = 0"],
    },
    Row {
        member: "rightClickDelay",
        target: "horizon_client::game::hand::Game<'_>::tick_local_hand",
        kind: "HEAD",
        options: "bindings = [{ name = \"game\", ty = \"&mut Game<'_>\", value = \"&mut *self\" }]",
        helper: "fn no_use_delay(game: &mut Game<'_>) {\n    game.clicks.right_click_delay = 0;\n}",
        sites: 0,
        shows: &["right_click_delay = 0"],
    },
    Row {
        member: "getNightVisionScale",
        target: "horizon_client::game::sculk::Game<'_>::night_vision_intensity",
        kind: "RETURN",
        options: "bindings = [{ name = \"scale\", ty = \"f32\", value = \"$value\" }]",
        helper: "fn always_bright(scale: f32) -> f32 {\n    scale.max(1.0)\n}",
        sites: 0,
        shows: &["scale.max(1.0)"],
    },
    Row {
        member: "onUseTick",
        target: "horizon_client::game::brush::Game<'_>::tick_brush",
        kind: "HEAD",
        options: "cancellable = true\nbindings = [{ name = \"ticks\", ty = \"u32\", value = \"ticks\" }]",
        helper: "fn slow_brush(ticks: u32) -> ::core::ops::ControlFlow<()> {\n    if ticks % 2 == 1 {\n        return ::core::ops::ControlFlow::Break(());\n    }\n    ::core::ops::ControlFlow::Continue(())\n}",
        sites: 0,
        shows: &["ticks % 2 == 1"],
    },
    Row {
        member: "update",
        target: "horizon_client::game::maps::Game<'_>::update_map",
        kind: "HEAD",
        options: "cancellable = true\nbindings = [{ name = \"id\", ty = \"i32\", value = \"id\" }]",
        helper: "fn frozen_map(id: i32) -> ::core::ops::ControlFlow<()> {\n    if id == 7 {\n        return ::core::ops::ControlFlow::Break(());\n    }\n    ::core::ops::ControlFlow::Continue(())\n}",
        sites: 0,
        shows: &["id == 7"],
    },
    Row {
        member: "isShaking",
        target: "horizon_client_lib::mobs::render::shaking",
        kind: "RETURN",
        options: "bindings = [{ name = \"shaking\", ty = \"bool\", value = \"$value\" }]",
        helper: "fn never_shake(shaking: bool) -> bool {\n    shaking && cfg!(debug_assertions)\n}",
        sites: 0,
        shows: &["cfg!(debug_assertions)"],
    },
    Row {
        member: "updateSpecialPrices",
        target: "horizon_client_lib::merchant::Session::update_special_prices",
        kind: "HEAD",
        options: "cancellable = true\nbindings = [{ name = \"villager\", ty = \"bool\", value = \"self.villager\" }]",
        helper: "fn no_special_prices(villager: bool) -> ::core::ops::ControlFlow<()> {\n    if villager {\n        return ::core::ops::ControlFlow::Break(());\n    }\n    ::core::ops::ControlFlow::Continue(())\n}",
        sites: 0,
        shows: &["if villager"],
    },
];

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// `(class, member, horizon)` of every `native` row of the table.
fn native_rows() -> Vec<(String, String, String)> {
    let table = std::fs::read_to_string(root().join("docs/mod-api/mixin-targets.tsv")).unwrap();
    table
        .lines()
        .skip(1)
        .map(|line| line.split('\t').collect::<Vec<_>>())
        .filter(|cells| cells[5] == "native")
        .map(|cells| {
            (
                cells[1].to_owned(),
                cells[2].to_owned(),
                cells[6].to_owned(),
            )
        })
        .collect()
}

fn copies() -> crate::patch::PatchCrate {
    let targets: Vec<String> = ROWS
        .iter()
        .map(|r| r.target.to_owned())
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect();
    let only: BTreeSet<String> = targets.iter().map(|t| key(t)).collect();
    let index = index_of(&root(), &BTreeSet::new(), Some(&only)).unwrap();
    let helpers: String = ROWS
        .iter()
        .map(|r| format!("{} {} ", r.helper, r.options))
        .collect();
    let mut extras = Extras::default();
    crate::patch::idents_in(&helpers.parse().unwrap(), &mut extras.idents);
    match generate(&root(), "horizon_patch", &targets, &extras, &index) {
        Ok(crate_) => crate_,
        Err(refusals) => panic!(
            "{}",
            refusals
                .iter()
                .map(|r| format!("{r}\n"))
                .collect::<String>()
        ),
    }
}

/// The table's `native` rows and this file's rows are the same set, row for row.
fn table_matches_rows() {
    let table = native_rows();
    let tested: BTreeSet<_> = ROWS.iter().map(|r| r.target).collect();
    let listed: BTreeSet<_> = table.iter().map(|(_, _, t)| t.as_str()).collect();
    assert_eq!(
        listed, tested,
        "the table's native rows and this test's rows differ"
    );
    for row in ROWS {
        assert!(
            table
                .iter()
                .any(|(_, m, t)| m == row.member && t == row.target),
            "{}: not a native row of the table for {}",
            row.target,
            row.member
        );
    }
}

mod tests {
    use super::*;
    #[test]
    #[ignore = "daily"]
    fn every_native_row_resolves_and_copies() {
        table_matches_rows();
        let crate_ = copies();
        // one copy per target function; several rows may patch the same one
        let targets: BTreeSet<_> = ROWS.iter().map(|r| r.target).collect();
        assert_eq!(crate_.patched.len(), targets.len());
        for row in ROWS {
            let patched = crate_
                .patched
                .iter()
                .find(|p| p.target == row.target)
                .unwrap_or_else(|| panic!("{} has no copy", row.target));
            assert!(patched.install.is_some(), "{} has no install", row.target);
        }
    }

    /// Runs the tool the launcher runs: `HORIZON_MIXINS_BIN` is the `horizon-mixins` executable built from
    /// `mixins_tool::REV` with `tools/mixins/narrow-reference-rule.patch` applied (the launcher's `tools/` folder
    /// holds it as `bin/horizon-mixins`).
    #[test]
    #[ignore = "manual: needs HORIZON_MIXINS_BIN, the patched horizon-mixins tool"]
    fn every_native_row_applies_with_the_pinned_tool() {
        table_matches_rows();
        let tool = std::env::var("HORIZON_MIXINS_BIN").expect("HORIZON_MIXINS_BIN");
        let crate_ = copies();
        let work = tempfile::tempdir().unwrap();
        let workspace = work.path().join("patch-workspace");
        let names: Vec<_> = crate_.libs.iter().map(|(n, _)| n.as_str()).collect();
        let put = |path: PathBuf, text: &str| {
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(path, text).unwrap();
        };
        put(
            workspace.join("Cargo.toml"),
            &format!(
                "[workspace]\nmembers = [{}]\nresolver = \"2\"\n",
                names
                    .iter()
                    .map(|n| format!("\"{n}\""))
                    .collect::<Vec<_>>()
                    .join(", ")
            ),
        );
        put(
            workspace.join("Cargo.lock"),
            &format!(
                "version = 4\n{}",
                names
                    .iter()
                    .map(|n| format!("\n[[package]]\nname = \"{n}\"\nversion = \"0.0.0\"\n"))
                    .collect::<String>()
            ),
        );
        put(
            workspace.join(".horizon-revision"),
            "0123456789abcdef0123456789abcdef01234567",
        );
        for (name, lib) in &crate_.libs {
            put(
                workspace.join(name).join("Cargo.toml"),
                &format!(
                    "[package]\nname = \"{name}\"\nversion = \"0.0.0\"\nedition = \"2024\"\n\n[lib]\npath = \"src/lib.rs\"\n"
                ),
            );
            put(workspace.join(name).join("src/lib.rs"), lib);
        }
        let mods = work.path().join("patch-mods");
        let mut manifest = String::from(
            "[mod]\nid = \"rows\"\nversion = \"0.1.0\"\n\n[compatibility]\nhorizon_revision = \"0123456789abcdef0123456789abcdef01234567\"\n",
        );
        for (n, row) in ROWS.iter().enumerate() {
            let patched = crate_
                .patched
                .iter()
                .find(|p| p.target == row.target)
                .unwrap();
            for site in 0..row.sites.max(1) {
                let ordinal = if row.sites > 0 {
                    format!("\nordinal = {site}")
                } else {
                    String::new()
                };
                manifest += &format!(
                    "\n[[injection]]\nid = \"row{n}-{site}\"\ntarget = {:?}\nkind = {:?}\nhelper = \"row{n}.rs\"\n{}{ordinal}\n",
                    patched.id, row.kind, row.options
                );
            }
            put(mods.join("rows").join(format!("row{n}.rs")), row.helper);
        }
        put(mods.join("rows/horizon-mixin.toml"), &manifest);
        let applied = work.path().join("patch-applied");
        let output = std::process::Command::new(&tool)
            .arg("apply")
            .arg("--workspace")
            .arg(&workspace)
            .arg("--mods")
            .arg(&mods)
            .arg("--out")
            .arg(&applied)
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "{}{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
        let text: String = names
            .iter()
            .map(|n| std::fs::read_to_string(applied.join(n).join("src/lib.rs")).unwrap())
            .collect();
        // Keep the patched source for a compile check by hand.
        if let Ok(keep) = std::env::var("HORIZON_KEEP_PATCHED") {
            let _ = std::fs::remove_dir_all(&keep);
            copy_dir(&applied, Path::new(&keep));
        }
        let squeezed: String = text.split_whitespace().collect();
        for row in ROWS {
            for needle in row.shows {
                let needle: String = needle.split_whitespace().collect();
                let found = squeezed.matches(&needle).count();
                assert!(
                    found >= 1,
                    "{}: the patched source lacks `{needle}`",
                    row.target
                );
                if row.sites > 0 {
                    assert_eq!(
                        found, row.sites as usize,
                        "{}: `{needle}` once per site",
                        row.target
                    );
                }
            }
        }
    }
}
fn copy_dir(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).unwrap();
    for entry in std::fs::read_dir(from).unwrap().flatten() {
        let (src, dst) = (entry.path(), to.join(entry.file_name()));
        if src.is_dir() {
            copy_dir(&src, &dst);
        } else {
            std::fs::copy(&src, &dst).unwrap();
        }
    }
}
