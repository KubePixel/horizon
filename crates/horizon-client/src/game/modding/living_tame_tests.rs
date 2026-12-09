#![cfg(test)]
//! `LivingRef::tame` (`living_tame`): `AbstractHorse.tameWithName` and `TamableAnimal.tame` by a
//! player a mod names, with the `tame_animal` trigger, and the hearts for a horse only.
use crate::game::game_tests::tests::server_game;
use crate::game::native_entity_refs::tests::bind_local_player;
use horizon_client::{chunk::Chunk, mobs::spawn_rules::Reason, motion::PlayerMotion};
use horizon_core::geometry::Vec3;

const ADV: &str = "minecraft:husbandry/tame_an_animal";
const CRITERION: &str = "tamed_animal";
const UUID: u128 = (413u128 << 96) | 1;

#[test]
#[ignore = "daily"]
fn a_mod_tames_a_horse_and_a_wolf_for_a_player() {
    let mut resources = None;
    let mut game = server_game(&mut resources);
    game.options.dedicated = None;
    game.player = Some(PlayerMotion::new(game.motion, Vec3::new(4.5, 64.0, 4.5)).unwrap());
    bind_local_player(&mut game, 1, UUID);
    game.world_root =
        std::env::temp_dir().join(format!("horizon-living-tame-world-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&game.world_root);
    game.build_registries();
    game.set_allow_commands(true);
    assert!(game.run_command("reload"));
    assert!(game.adv.tree.get(ADV).is_some(), "the built-in advancement");
    game.world
        .chunks
        .insert((0, 0), std::sync::Arc::new(Chunk::empty(0, 0)));
    let mut spawn = |kind: &str| {
        let site = super::creatures::SpawnSite::Finalizing(Reason::Command);
        let id = game.spawn_mob(kind, [6.5, 64.0, 6.5], true, site).unwrap();
        (id, game.living(game.entity(id).unwrap()).unwrap())
    };
    let (wolf_id, wolf) = spawn("minecraft:wolf");
    let (_, horse) = spawn("minecraft:horse");
    let (_, cow) = spawn("minecraft:cow");
    let player = game.player(UUID).expect("the player's handle");
    // The hearts as the game asks for them, whatever the particle setting.
    let hearts = |game: &mut super::Game<'_>| {
        let asked = game
            .particles
            .requested
            .replace(Vec::new())
            .unwrap_or_default();
        let heart = horizon_client::particles::ParticleType::from_name("heart").unwrap();
        asked
            .iter()
            .filter(|(options, ..)| options.ty == heart)
            .count()
    };

    // TamableAnimal.tame: owner, the wolf's side effects and the trigger; no hearts.
    game.particles.requested = Some(Vec::new());
    assert!(game.living_tame(wolf, player));
    assert_eq!(game.living_is_tamed(wolf), Some(true));
    assert_eq!(game.living_owner(wolf), Some(UUID));
    let health = game.mobs.iter().find(|m| m.id == wolf_id).unwrap().health;
    assert_eq!(health, 40.0, "Wolf.applyTamingSideEffects heals it to 40");
    assert!(game.adv.progress.has(ADV, CRITERION));
    assert_eq!(hearts(&mut game), 0, "TamableAnimal.tame sends no hearts");

    // AbstractHorse.tameWithName: the same, and entity event 7's hearts.
    assert!(game.run_command(&format!("advancement revoke @s only {ADV} {CRITERION}")));
    assert!(!game.adv.progress.has(ADV, CRITERION));
    assert!(game.living_tame(horse, player));
    assert_eq!(game.living_is_tamed(horse), Some(true));
    assert_eq!(game.living_owner(horse), Some(UUID));
    assert!(game.adv.progress.has(ADV, CRITERION));
    // AbstractHorse.spawnTamingParticles: 7 hearts.
    assert_eq!(hearts(&mut game), 7, "tameWithName draws the hearts");

    assert!(!game.living_tame(cow, player), "a cow cannot be tamed");
    let stale = game
        .living(mod_api::EntityRef::new(
            mod_api::WorldEpoch::new(horse.entity().epoch().get().wrapping_add(1)),
            horse.entity().id(),
        ))
        .map_or(true, |stale| !game.living_tame(stale, player));
    assert!(stale, "a stale handle tames nothing");
    let _ = std::fs::remove_dir_all(&game.world_root);
}
