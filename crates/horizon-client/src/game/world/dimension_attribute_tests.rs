//! `modify_dimension_attributes` (Fabric's `DimensionEvents.MODIFY_ATTRIBUTES`): a mod edits a
//! vanilla dimension type's environment attributes at a world's open.
use crate::game::native_entity_refs::tests::with_game;
use horizon_client::environment::{Environment, Sample};
use horizon_core::LevelKey;
use horizon_world::{dimension_type::DimensionFacts, environment_attributes::Value};
use mod_api::Hooks;
use std::sync::{Arc, Mutex};

/// Makes the Overworld's water boil and lifts its clouds; hears every type it is asked about.
struct OverworldEdit(Arc<Mutex<Vec<String>>>);
#[mod_api::__subscriptions]
impl Hooks for OverworldEdit {
    fn modify_dimension_attributes(
        &self,
        _: &mut dyn mod_api::ServerHost,
        event: &mut mod_api::ModifyDimensionAttributesEvent<'_>,
    ) {
        self.0.lock().unwrap().push(event.dimension_type.to_owned());
        if event.dimension_type == "minecraft:overworld" {
            event
                .attributes
                .push(("minecraft:gameplay/water_evaporates".into(), "true".into()));
            event
                .attributes
                .push(("minecraft:visual/cloud_height".into(), "300.0".into()));
        }
    }
}

/// Puts the vanilla levels' types and attribute tables back, as the test found them.
struct Restore(Vec<(LevelKey, DimensionFacts)>);
impl Drop for Restore {
    fn drop(&mut self) {
        DimensionFacts::set_levels(std::mem::take(&mut self.0));
        DimensionFacts::set_attribute_edits(Default::default());
        Environment::set_level_attributes(Vec::new());
    }
}

fn cloud_height(environment: &Environment) -> Option<f32> {
    match environment.value("visual/cloud_height", &Sample::default())? {
        Value::Float(height) => Some(height),
        _ => None,
    }
}

#[test]
#[ignore = "daily"]
fn a_mod_changes_a_vanilla_dimensions_attributes() {
    let asked = Arc::new(Mutex::new(Vec::new()));
    let mods: mod_api::Mods = vec![mod_api::ModEntry::new(
        "coverage",
        Box::new(OverworldEdit(asked.clone())),
    )]
    .into();
    mod_platform::testing::with_mods(mods, || {
        with_game(|game| {
            let _restore = Restore(Vec::new());
            assert!(!game.dimension_type().water_evaporates);
            assert_eq!(cloud_height(game.dim_environment()), Some(192.33));

            game.modify_dimension_attributes();

            assert_eq!(
                *asked.lock().unwrap(),
                [
                    "minecraft:overworld",
                    "minecraft:the_nether",
                    "minecraft:the_end"
                ]
            );
            // The server's gameplay reads the new value...
            assert!(game.dimension_type().water_evaporates);
            assert_eq!(game.dimension_type().cloud_height, 300.0);
            // ...and so does the level's environment the sky and clouds are drawn from.
            assert_eq!(cloud_height(game.dim_environment()), Some(300.0));
            // Clients are sent it; an unedited type is not changed.
            let sent = DimensionFacts::attribute_edits("minecraft:overworld").unwrap();
            assert_eq!(sent["minecraft:gameplay/water_evaporates"], true);
            assert_eq!(
                DimensionFacts::attribute_edits("minecraft:the_nether"),
                None
            );
            assert!(DimensionFacts::of_level(LevelKey::NETHER).water_evaporates);
            assert!(!DimensionFacts::of_level(LevelKey::END).water_evaporates);
        });
    });
}
