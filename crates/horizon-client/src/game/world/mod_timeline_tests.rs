//! A mod's timeline (a data-driven registry entry) joins a dimension's environment through the
//! vanilla timeline tag it appends to, as a data pack's would.
use horizon_client::environment::Sample;
use horizon_world::environment_attributes::Value;
use std::path::PathBuf;

#[test]
#[ignore = "daily"]
fn a_mods_timeline_in_a_vanilla_tag_joins_the_end_environment() {
    let base = PathBuf::from(std::env::var_os("HORIZON_TEST_RESOURCES").unwrap());
    let scratch = tempfile::tempdir().unwrap();
    let dir = scratch.path().join("endglow");
    for (name, text) in [
        (
            "horizon-mod.toml",
            "id = \"endglow\"\nname = \"endglow\"\nversion = \"1.0\"\napi = \"0.2\"\ncapabilities = [\"registries\"]\nnamespaces = []\n",
        ),
        (
            "data/endglow/timeline/end_light.json",
            r#"{"clock":"minecraft:the_end","tracks":{"minecraft:visual/sky_light_factor":{"keyframes":[{"ticks":0,"value":0.75}]}}}"#,
        ),
        (
            "data/minecraft/tags/timeline/in_end.json",
            r#"{"values":["endglow:end_light"]}"#,
        ),
    ] {
        let path = dir.join(name);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text).unwrap();
    }
    let package = horizon_mod_package::Package::read(&dir).unwrap();
    let endglow = horizon_client::mod_content::ContentMod {
        id: package.manifest.id.clone(),
        content: horizon_mod_package::content::Content::read(&dir, &package.manifest).unwrap(),
        jars: Vec::new(),
    };
    let inventory = horizon_mod_package::enabled::EnabledMods::new([(
        "endglow".to_owned(),
        mod_api::Side::Both,
    )]);
    let mods = [endglow];
    let cache = scratch.path().join("cache");
    let jar_store = std::path::Path::new("");
    // As the game opens a content root (`mods::content_root`): build it, then resolve its layers.
    let prepared =
        horizon_client::mod_content::resource_root(&base, jar_store, &mods, &cache, &inventory)
            .unwrap();
    let root =
        horizon_client::mod_content::resolved_resources(&base, prepared, jar_store, &mods, cache)
            .unwrap();

    let end = super::world_rest::dimension_environment(&root, "the_end").unwrap();

    // The End's own type sets 0; the mod's timeline, after the vanilla ones, overrides it.
    assert_eq!(
        end.value("visual/sky_light_factor", &Sample::default()),
        Some(Value::Float(0.75))
    );
}
