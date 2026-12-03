#![cfg(test)]
//! A block part sets the sound a bucket plays picking up from it (`bucket_pickup_sound`).
use crate::game::native_entity_refs::tests::with_game;
use mod_api::{BlockPart, Hooks, Host, ModEntry, Registrar};

struct Quiet;
#[mod_api::horizon_part]
impl BlockPart for Quiet {
    fn bucket_pickup_sound(&self, _: &dyn Host, event: &mut mod_api::BucketPickupSoundEvent) {
        *event.sound = mod_api::Identifier::parse("minecraft:block.glass.break").unwrap();
    }
}
struct Parts;
#[mod_api::__subscriptions]
impl Hooks for Parts {
    fn register(&self, r: &mut dyn Registrar, _: &mod_api::RegistrationContext) {
        let key = r.block_key("minecraft:glass");
        r.block_part(key, Quiet);
    }
}

#[test]
#[ignore = "daily"]
fn a_block_part_sets_the_sound_a_bucket_plays_picking_up_from_it() {
    let mods: mod_api::Mods = vec![ModEntry::new("quiet", Box::new(Parts))].into();
    mod_platform::testing::with_mods(mods.clone(), || {
        crate::game::api_values::install_parts(&mods).unwrap();
        with_game(|game| {
            let registry = game.pack.assets.registry;
            let glass = registry.default_state("minecraft:glass").unwrap();
            let stone = registry.default_state("minecraft:stone").unwrap();
            let played = |game: &mut crate::game::Game<'_>, state| {
                game.audio.capture = Some(Vec::new());
                game.play_bucket_fill_sound_from(
                    "minecraft:water_bucket",
                    [0.5, 64.5, 0.5],
                    Some((state, [0, 64, 0])),
                );
                game.audio
                    .capture
                    .take()
                    .unwrap()
                    .iter()
                    .map(|p| p.event.to_string())
                    .collect::<Vec<_>>()
            };
            assert_eq!(played(game, glass), ["minecraft:block.glass.break"]);
            assert_eq!(played(game, stone), ["minecraft:item.bucket.fill"]);
        });
    });
}
