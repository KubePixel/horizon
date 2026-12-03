//! `IEntityExtension` entity part methods: `can_start_swimming`, `fluid_motion_scale`,
//! `classification`, `block_bounciness`, `copy_attachments_from` and `send_pairing_data`.
use super::native_entity_refs::tests::{run_fresh_cases, with_game};
use horizon_client::mobs::Mob;
use horizon_core::geometry::Vec3;
use std::sync::atomic::{AtomicI32, AtomicU32, Ordering};

static COPIED: AtomicI32 = AtomicI32::new(0);
static PAIRED: AtomicU32 = AtomicU32::new(0);
static BOUNCES: AtomicU32 = AtomicU32::new(0);

struct Extended;
#[mod_api::horizon_part]
impl mod_api::EntityPart for Extended {
    fn can_start_swimming(
        &self,
        _: &dyn mod_api::Host,
        event: &mut mod_api::CanStartSwimmingEvent<'_>,
    ) {
        assert!(event.swims);
        event.swims = false;
    }
    fn fluid_motion_scale(
        &self,
        _: &dyn mod_api::Host,
        event: &mut mod_api::FluidMotionScaleEvent<'_>,
    ) {
        assert_eq!(event.fluid, "minecraft:water");
        event.scale = 0.028;
    }
    fn classification(&self, _: &dyn mod_api::Host, event: &mut mod_api::ClassificationEvent<'_>) {
        *event.category = mod_api::MobCategory::Monster;
    }
    fn block_bounciness(
        &self,
        _: mod_api::LevelSide<'_>,
        event: &mut mod_api::BlockBouncinessEvent<'_>,
    ) {
        BOUNCES.fetch_add(1, Ordering::Relaxed);
        event.factor = 0.5;
    }
    fn copy_attachments_from(
        &self,
        _: &mut dyn mod_api::ServerHost,
        event: &mut mod_api::CopyAttachmentsFromEvent<'_>,
    ) {
        COPIED.store(
            event.from * if event.was_death { -1 } else { 1 },
            Ordering::SeqCst,
        );
    }
    fn send_pairing_data(
        &self,
        _: &mut dyn mod_api::ServerHost,
        event: &mut mod_api::SendPairingDataEvent<'_>,
    ) {
        PAIRED.store(event.entity, Ordering::SeqCst);
    }
}
struct ExtendedMod;
#[mod_api::__subscriptions]
impl mod_api::Hooks for ExtendedMod {
    fn register(&self, r: &mut dyn mod_api::Registrar, _: &mod_api::RegistrationContext) {
        r.entity_part("minecraft:pig", Extended);
        r.entity_part("minecraft:player", Extended);
    }
}

fn install() {
    let entries = || vec![mod_api::ModEntry::new("ext", Box::new(ExtendedMod))];
    mod_platform::__private::install(entries().into());
    crate::game::api_values::install_parts(&entries()).unwrap();
}

/// A pig's parts answer the swim, stroke scale, category, attachment copy and pairing questions;
/// a cow, with no part, keeps the fluid's and the type's own answers.
#[test]
#[ignore = "daily"]
fn entity_parts_answer_the_extension_questions_for_their_type() {
    if run_fresh_cases(
        "game::entity_extension_parts_tests::entity_parts_answer_the_extension_questions_for_their_type",
        "HORIZON_EXTENSION_PART_CHILD",
        &["valid"],
    ) {
        return;
    }
    install();
    with_game(|game| {
        game.resolve_parts().unwrap();
        game.next_entity = game.next_entity.max(3);
        let pig = game.res.mob_types().get("minecraft:pig").unwrap().clone();
        let cow = game.res.mob_types().get("minecraft:cow").unwrap().clone();
        game.mobs
            .push(Mob::new(1, pig, Vec3::new(0.5, 64.0, 0.5), 0.0));
        game.mobs
            .push(Mob::new(2, cow, Vec3::new(2.5, 64.0, 0.5), 0.0));
        for m in &mut game.mobs {
            m.fluids.in_water = true;
        }
        game.sync_fluid_parts();
        let (pig, cow) = (&game.mobs[0].extra, &game.mobs[1].extra);
        assert_eq!(
            (pig.swim_ask, pig.fluid_scale_ask),
            (Some(false), Some(0.028))
        );
        assert_eq!((cow.swim_ask, cow.fluid_scale_ask), (None, None));
        let (a, b) = (game.entity(1).unwrap(), game.entity(2).unwrap());
        assert_eq!(
            game.entity_classification(a),
            Some(mod_api::MobCategory::Monster)
        );
        assert_eq!(
            game.entity_classification(b),
            Some(mod_api::MobCategory::Creature)
        );
        game.part_copy_attachments_from(1, "minecraft:pig", 7, true);
        assert_eq!(COPIED.load(Ordering::SeqCst), -7);
        game.part_copy_attachments_from(2, "minecraft:cow", 9, false);
        assert_eq!(COPIED.load(Ordering::SeqCst), -7);
        game.part_send_pairing_data("minecraft:pig", 5, "p", 1, 6);
        assert_eq!(PAIRED.load(Ordering::SeqCst), 1);
        game.part_send_pairing_data("minecraft:cow", 5, "p", 2, 6);
        assert_eq!(PAIRED.load(Ordering::SeqCst), 1);
    });
}

/// The player's part sets the restitution it takes from glass (which has none): it bounces.
#[test]
#[ignore = "daily"]
fn an_entity_part_sets_the_bounce_its_type_takes_from_a_block() {
    use horizon_client::motion::{MotionWorld, PlayerMotion};
    use std::sync::Arc;
    if run_fresh_cases(
        "game::entity_extension_parts_tests::an_entity_part_sets_the_bounce_its_type_takes_from_a_block",
        "HORIZON_BOUNCINESS_PART_CHILD",
        &["valid"],
    ) {
        return;
    }
    install();
    crate::game::native_hooks::install_block_contact_hooks();
    with_game(|game| {
        game.world
            .chunks
            .insert((0, 0), Arc::new(horizon_client::chunk::Chunk::empty(0, 0)));
        let glass = game
            .pack
            .assets
            .registry
            .default_state("minecraft:glass")
            .unwrap();
        game.world.set(3, 64, 5, glass).unwrap();
        let mut player = PlayerMotion::new(game.motion, Vec3::new(3.5, 65.25, 5.5)).unwrap();
        player.velocity.y = -1.0;
        let mut world = MotionWorld {
            entities: &[],
            player: &mut player,
            scene: &mut game.world,
            assets: &game.pack.assets,
            collision_binding: game.collision,
            resources: game.motion,
            health: &game.health_resources,
            loop_context: &game.loop_context,
            damage_hooks: &game.damage_hooks,
            tag_items: Some(game.res.items()),
            block_registries: Some(&game.pack.block_registries),
        };
        world
            .controlled_simulation_tick(Default::default())
            .unwrap();
        assert!(BOUNCES.load(Ordering::Relaxed) >= 1);
        assert!(player.velocity.y > 0.0, "bounced: {}", player.velocity.y);
    });
}
