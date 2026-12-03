//! `EntityPart::hit_parts` and `hurt_part` (NeoForge's `isMultipartEntity` and `getParts`): a pig
//! with a head part in front and a tail part off to the side.
use super::native_entity_refs::tests::{run_fresh_cases, with_game};
use horizon_client::chunk::Chunk;
use horizon_client::mobs::Mob;
use horizon_client::motion::PlayerMotion;
use horizon_core::geometry::Vec3;
use std::sync::{Arc, Mutex};

static TOLD: Mutex<Vec<(String, f32)>> = Mutex::new(Vec::new());

struct Segmented;
#[mod_api::horizon_part]
impl mod_api::EntityPart for Segmented {
    fn hit_parts(
        &self,
        _: &dyn mod_api::Host,
        _: mod_api::EntityRef,
    ) -> Vec<mod_api::EntityPartBox> {
        let mut ghost = mod_api::EntityPartBox::new("ghost", [-6.0, 0.0, 0.0], 1.0, 1.0);
        ghost.hittable = false;
        vec![
            mod_api::EntityPartBox::new("head", [0.0, 0.2, -1.0], 0.4, 0.4),
            mod_api::EntityPartBox::new("tail", [1.6, 0.2, 0.0], 0.4, 0.4),
            ghost,
        ]
    }
    fn hurt_part(
        &self,
        _: &dyn mod_api::Host,
        _: mod_api::EntityRef,
        part: &str,
        amount: f32,
    ) -> f32 {
        TOLD.lock().unwrap().push((part.to_owned(), amount));
        match part {
            "head" => amount * 3.0,
            _ => amount * 0.5,
        }
    }
}
struct SegmentedMod;
#[mod_api::__subscriptions]
impl mod_api::Hooks for SegmentedMod {
    fn register(&self, r: &mut dyn mod_api::Registrar, _: &mod_api::RegistrationContext) {
        r.entity_part("minecraft:pig", Segmented);
    }
}

fn aim_at(game: &mut super::Game<'_>, to: [f64; 3]) {
    let eye = game.eye_position().expect("player");
    let (dx, dy, dz) = (to[0] - eye[0], to[1] - eye[1], to[2] - eye[2]);
    game.yaw = (-dx).atan2(dz).to_degrees() as f32;
    game.pitch = (-dy).atan2((dx * dx + dz * dz).sqrt()).to_degrees() as f32;
}

/// A player's blows and aim meet a pig's part boxes: a hit on a part reaches the pig and names the
/// part, a ray that misses the pig's own box but meets a part hits it, a ghost part and a cow with
/// no part change nothing.
#[test]
#[ignore = "daily"]
fn a_hit_part_takes_the_ray_and_the_blow_for_its_parent() {
    if run_fresh_cases(
        "game::hit_parts_tests::a_hit_part_takes_the_ray_and_the_blow_for_its_parent",
        "HORIZON_HIT_PARTS_CHILD",
        &["valid"],
    ) {
        return;
    }
    let entries = || vec![mod_api::ModEntry::new("segments", Box::new(SegmentedMod))];
    mod_platform::__private::install(entries().into());
    crate::game::api_values::install_parts(&entries()).unwrap();
    with_game(|game| {
        game.resolve_parts().unwrap();
        game.build_registries();
        game.next_entity = game.next_entity.max(3);
        game.world
            .chunks
            .insert((0, 0), Arc::new(Chunk::empty(0, 0)));
        game.player = Some(PlayerMotion::new(game.motion, Vec3::new(0.5, 64.0, 0.5)).unwrap());
        let pig = game.res.mob_types().get("minecraft:pig").unwrap().clone();
        let cow = game.res.mob_types().get("minecraft:cow").unwrap().clone();
        game.mobs
            .push(Mob::new(1, pig, Vec3::new(0.5, 64.0, 2.0), 0.0));
        game.mobs
            .push(Mob::new(2, cow, Vec3::new(0.5, 64.0, -1.5), 0.0));
        for m in &mut game.mobs {
            m.no_ai = true;
        }
        game.sync_hit_parts();
        assert_eq!(
            game.mobs[0].extra.hit_parts.len(),
            2,
            "the ghost is dropped"
        );
        assert!(game.mobs[1].extra.hit_parts.is_empty());
        let named = |game: &super::Game<'_>| game.entity(1).unwrap();
        assert_eq!(game.entity_is_multipart(named(game)), Some(true));
        assert_eq!(
            game.entity_is_multipart(game.entity(2).unwrap()),
            Some(false)
        );

        let centre = |game: &super::Game<'_>, part: &str| {
            let b = game.mobs[0]
                .extra
                .hit_parts
                .iter()
                .find(|(n, _)| n == part)
                .unwrap()
                .1;
            let (lo, hi) = (b.min_position(), b.max_position());
            [
                (lo.x + hi.x) / 2.0,
                (lo.y + hi.y) / 2.0,
                (lo.z + hi.z) / 2.0,
            ]
        };

        // The tail stands 3 blocks to the side: the ray to it misses the pig's own box.
        let tail = centre(game, "tail");
        aim_at(game, tail);
        let parent_only = {
            let (eye, dir) = game.aim().unwrap();
            super::ray_box(eye, dir, 6.0, game.mobs[0].bounds())
        };
        assert!(parent_only.is_none(), "the ray misses the pig's own box");
        assert_eq!(game.mob_hit_within(6.0).map(|h| h.0), Some(0));
        game.attack_ticks = 20;
        let before = game.mobs[0].health;
        assert!(game.attack(), "the blow reached the pig through its tail");
        let told = std::mem::take(&mut *TOLD.lock().unwrap());
        assert_eq!(told.len(), 1);
        assert_eq!(told[0].0, "tail");
        let dealt = before - game.mobs[0].health;
        assert!(
            (dealt - told[0].1 * 0.5).abs() < 1e-4,
            "{dealt} of {}",
            told[0].1
        );

        // The head: a blow on it is scaled by its own answer.
        game.mobs[0].invulnerable = 0;
        game.mobs[0].last_hurt = 0.0;
        let head = centre(game, "head");
        aim_at(game, head);
        game.attack_ticks = 20;
        let before = game.mobs[0].health;
        assert!(game.attack());
        let told = std::mem::take(&mut *TOLD.lock().unwrap());
        assert_eq!(told.len(), 1);
        assert_eq!(told[0].0, "head");
        let dealt = before - game.mobs[0].health;
        assert!((dealt - told[0].1 * 3.0).abs() < 1e-4, "{dealt}");

        // A projectile that stops at the tail's box is told it hit the tail; a miss is not told.
        let shot = |at: Vec3| {
            let mut p = horizon_client::projectiles::Projectile::new(
                horizon_client::projectiles::ProjectileKind::Arrow {
                    base_damage: 2.0,
                    critical: false,
                    effect: None,
                },
                at,
                None,
            );
            p.id = 900;
            p
        };
        game.mobs[0].invulnerable = 0;
        game.mobs[0].last_hurt = 0.0;
        let targets = game.projectile_targets();
        let own = |t: &[(horizon_client::mobs::Who, _)]| {
            t.iter()
                .filter(|(w, _)| *w == horizon_client::mobs::Who::Mob(1))
                .count()
        };
        assert_eq!(own(&targets), 3, "the pig's box and its two parts");
        let at = Vec3::new(tail[0] - 0.2, tail[1], tail[2]);
        let mut damage = horizon_client::mobs::Damage::of(horizon_client::mobs::DamageKind::Arrow);
        damage.from = Some([0.0, 70.0, 0.0]);
        assert!(game.damage_projectile_with_weapon(&shot(at), 1, 2.0, damage, None));
        let told = std::mem::take(&mut *TOLD.lock().unwrap());
        assert_eq!(told, [("tail".to_owned(), 2.0)]);

        // A cow with no part: unchanged, nothing asked.
        let cow_centre = game.mobs[1].center();
        aim_at(game, cow_centre);
        game.attack_ticks = 20;
        let before = game.mobs[1].health;
        assert!(game.attack());
        assert!(TOLD.lock().unwrap().is_empty());
        assert!(game.mobs[1].health < before);

        // The ghost's box is passed through: aim at where it stands.
        aim_at(game, [-5.5, 64.5, 2.0]);
        assert!(game.mob_hit_within(20.0).is_none());
    });
}

/// A llama's spit (not an arrow) stopped at the pig's tail is told the part: the blow is scaled by
/// the tail's answer, and one that stops at the pig's own box is not told.
#[test]
#[ignore = "daily"]
fn a_non_arrow_projectile_hurts_the_part_it_struck() {
    if run_fresh_cases(
        "game::hit_parts_tests::a_non_arrow_projectile_hurts_the_part_it_struck",
        "HORIZON_HIT_PARTS_SPIT_CHILD",
        &["valid"],
    ) {
        return;
    }
    let entries = || vec![mod_api::ModEntry::new("segments", Box::new(SegmentedMod))];
    mod_platform::__private::install(entries().into());
    crate::game::api_values::install_parts(&entries()).unwrap();
    with_game(|game| {
        game.resolve_parts().unwrap();
        game.build_registries();
        game.next_entity = game.next_entity.max(3);
        game.world
            .chunks
            .insert((0, 0), Arc::new(Chunk::empty(0, 0)));
        game.player = Some(PlayerMotion::new(game.motion, Vec3::new(0.5, 64.0, 0.5)).unwrap());
        let pig = game.res.mob_types().get("minecraft:pig").unwrap().clone();
        game.mobs
            .push(Mob::new(1, pig, Vec3::new(0.5, 64.0, 2.0), 0.0));
        game.mobs[0].no_ai = true;
        game.sync_hit_parts();
        let tail = game.mobs[0]
            .extra
            .hit_parts
            .iter()
            .find(|(n, _)| n == "tail")
            .unwrap()
            .1;
        let (lo, hi) = (tail.min_position(), tail.max_position());
        let spit = |at: Vec3| {
            let mut p = horizon_client::projectiles::Projectile::new(
                horizon_client::projectiles::ProjectileKind::LlamaSpit,
                at,
                Some(horizon_client::mobs::Who::Mob(9)),
            );
            p.id = 901;
            p
        };
        let hit = |game: &mut super::Game<'_>, at: Vec3| {
            game.mobs[0].invulnerable = 0;
            game.mobs[0].last_hurt = 0.0;
            let before = game.mobs[0].health;
            let shot = spit(at);
            game.projectile_hit(
                &shot,
                horizon_client::projectiles::Hit::Entity {
                    who: horizon_client::mobs::Who::Mob(1),
                    at,
                },
            )
            .unwrap();
            before - game.mobs[0].health
        };

        let on_tail = Vec3::new((lo.x + hi.x) / 2.0, (lo.y + hi.y) / 2.0, (lo.z + hi.z) / 2.0);
        let dealt = hit(game, on_tail);
        let told = std::mem::take(&mut *TOLD.lock().unwrap());
        assert_eq!(told, [("tail".to_owned(), 1.0)]);
        assert!((dealt - 0.5).abs() < 1e-4, "{dealt}");

        // Far from every part: the pig takes the spit's own 1, nothing is asked.
        let dealt = hit(game, Vec3::new(0.5, 64.5, 2.0));
        assert!(TOLD.lock().unwrap().is_empty());
        assert!((dealt - 1.0).abs() < 1e-4, "{dealt}");
    });
}
