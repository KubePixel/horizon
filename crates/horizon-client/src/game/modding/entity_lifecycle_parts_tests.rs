//! `IEntityExtension.onAddedToLevel` and `onRemovedFromLevel`: the entity part methods
//! `added_to_level` and `removed_from_level`.
use super::native_entity_refs::tests::{run_fresh_cases, with_game};
use horizon_client::mobs::Mob;
use horizon_core::geometry::Vec3;
use std::sync::atomic::{AtomicI32, Ordering};

static ADDED: AtomicI32 = AtomicI32::new(0);
static REMOVED: AtomicI32 = AtomicI32::new(0);

struct Watching;
#[mod_api::horizon_part]
impl mod_api::EntityPart for Watching {
    fn added_to_level(&self, _: &dyn mod_api::Host, event: &mut mod_api::AddedToLevelEvent<'_>) {
        assert_eq!(event.kind, "minecraft:pig");
        ADDED.store(1, Ordering::SeqCst);
    }
    fn removed_from_level(
        &self,
        _: &dyn mod_api::Host,
        event: &mut mod_api::RemovedFromLevelEvent<'_>,
    ) {
        REMOVED.store(event.entity, Ordering::SeqCst);
    }
}
struct LifecycleMod;
#[mod_api::__subscriptions]
impl mod_api::Hooks for LifecycleMod {
    fn register(&self, r: &mut dyn mod_api::Registrar, _: &mod_api::RegistrationContext) {
        r.entity_part("minecraft:pig", Watching);
    }
}

/// A pig's part hears it join and leave; a cow, with no part, is not told.
#[test]
#[ignore = "daily"]
fn an_entity_part_hears_its_type_join_and_leave_the_level() {
    if run_fresh_cases(
        "game::entity_lifecycle_parts_tests::an_entity_part_hears_its_type_join_and_leave_the_level",
        "HORIZON_LIFECYCLE_PART_CHILD",
        &["valid"],
    ) {
        return;
    }
    let entries = || vec![mod_api::ModEntry::new("life", Box::new(LifecycleMod))];
    mod_platform::__private::install(entries().into());
    crate::game::api_values::install_parts(&entries()).unwrap();
    with_game(|game| {
        game.resolve_parts().unwrap();
        game.next_entity = game.next_entity.max(2);
        let cow = game.res.mob_types().get("minecraft:cow").unwrap().clone();
        game.mobs
            .push(Mob::new(1, cow, Vec3::new(0.5, 64.0, 0.5), 0.0));
        game.native_joins_flush(false, 0);
        assert_eq!(ADDED.load(Ordering::SeqCst), 0);
        let pig = game.res.mob_types().get("minecraft:pig").unwrap().clone();
        game.mobs
            .push(Mob::new(2, pig, Vec3::new(2.5, 64.0, 0.5), 0.0));
        game.native_joins_flush(false, 0);
        assert_eq!(ADDED.load(Ordering::SeqCst), 1);
        game.mobs.retain(|m| m.id != 1 && m.id != 2);
        game.native_leaves_flush();
        assert_eq!(REMOVED.load(Ordering::SeqCst), 2);
    });
}
