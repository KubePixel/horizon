//! A mod's general entity (`Registrar::declare_general_entity`) is tracked to
//! the players near it like any registered entity type (`ChunkMap.TrackedEntity`),
//! with its type's declared tracking range and update interval.
use super::*;

/// Declares `mymod:alpha` (the builder defaults) and `mymod:drone`, tracked
/// 2 chunks away and updated every 4 ticks.
struct Drones;

#[mod_api::__subscriptions]
impl mod_api::Hooks for Drones {
    fn register(&self, r: &mut dyn mod_api::Registrar, _: &mod_api::RegistrationContext) {
        for (path, chunks, interval) in [("drone", 2, 4), ("alpha", 5, 3)] {
            r.declare_general_entity(
                path,
                mod_api::GeneralEntityCategory::Misc,
                0.5,
                0.5,
                mod_api::GeneralSavePolicy::Save,
                true,
                chunks,
                interval,
                1,
                &[],
            )
            .unwrap();
        }
    }
}

fn entity(id: i32, kind: &str, x: f64) -> EntityState {
    EntityState {
        id,
        uuid: id as u128,
        kind: kind.into(),
        position: [x, 64.0, 0.5],
        ..EntityState::default()
    }
}

/// One tracking tick of the hub over `entities`.
fn track(hub: &mut Hub, entities: &[EntityState]) {
    let mut world = World::new(horizon_world::registry::BlockStateId(0), 0);
    let border = crate::worldborder::WorldBorder::default();
    let mut next_entity = 100;
    let mut ctx = TickCtx {
        sea_level: 63,
        world: &mut world,
        entities,
        next_entity: &mut next_entity,
        spawn: [0.5, 64.0, 0.5],
        spawn_angle: [0.0; 2],
        spawn_dimension: "minecraft:overworld",
        difficulty: 2,
        difficulty_locked: false,
        clock_rate: 1.0,
        tick_rate: 20.0,
        tick_frozen: false,
        tick_steps: Default::default(),
        collision: None,
        border: &border,
        streaming: None,
    };
    hub.ticks += 1;
    hub.track_entities(&mut ctx);
}

#[test]
fn a_general_entity_is_spawned_moved_and_removed_by_its_declared_settings() {
    mod_platform::__private::initialize().unwrap();
    {
        let _phase =
            mod_api::__private::PhaseOwner::scope(mod_api::__private::ModPhase::Registration);
        mod_platform::__private::part_tests::install_parts_fixture(&[mod_api::ModEntry::new(
            "mymod",
            Box::new(Drones),
        )])
        .unwrap();
    }
    // The wire ids follow the built-in registry's one type, in the frozen
    // registry's order: `mymod:alpha` 1, `mymod:drone` 2.
    assert_eq!(crate::lan::tracking::general_type_id("mymod:drone", 1), Some(2));
    assert_eq!(crate::lan::tracking::general_type_name(2, 1), Some("mymod:drone"));
    assert_eq!(crate::lan::tracking::general_type_name(1, 1), Some("mymod:alpha"));
    assert_eq!(crate::lan::tracking::general_type_name(3, 1), None);
    assert_eq!(
        crate::lan::tracking::settings("mymod:drone"),
        (2, 4, true)
    );

    let mut sync = SyncData::empty();
    sync.builtin.registries.insert(
        "minecraft:entity_type".into(),
        horizon_protocol::registry::Ids::from_names(vec!["minecraft:mooshroom".into()]),
    );
    let (mut hub, rx) = hub_with_sync(sync);
    hub.guests.update(0, |g| {
        g.sent_chunks.extend((0..4).map(|x| (x, 0)));
    });
    // The guest stands at x 0.5: a drone 31 blocks away is within its 2
    // chunks, one 40 blocks away is not, though a mooshroom there is (10).
    let near = entity(40, "mymod:drone", 31.5);
    let far = entity(41, "mymod:drone", 40.5);
    let cow = entity(42, "minecraft:mooshroom", 40.5);
    track(&mut hub, &[near.clone(), far.clone(), cow.clone()]);
    let tracker = &hub.guests[0].tracker;
    assert!(tracker.is_tracking(40) && !tracker.is_tracking(41) && tracker.is_tracking(42));
    let spawned: Vec<_> = sent(&rx)
        .into_iter()
        .filter_map(|p| match p {
            play::Clientbound::AddEntity(a) => Some((a.id, a.kind)),
            _ => None,
        })
        .collect();
    assert_eq!(spawned, [(40, 2), (42, 0)]);

    // Moving every tick, its moves go out every fourth tick.
    let mut moving = near;
    let mut moved = Vec::new();
    for tick in 0..12 {
        moving.position[0] -= 0.25;
        track(&mut hub, &[moving.clone(), far.clone(), cow.clone()]);
        let sent_move = sent(&rx).iter().any(|p| {
            matches!(
                p,
                play::Clientbound::MoveEntityPos(play::MoveEntityPos(m))
                    | play::Clientbound::MoveEntityPosRot(play::MoveEntityPosRot(m))
                    if m.id == 40
            ) || matches!(p, play::Clientbound::EntityPositionSync(s) if s.id == 40)
        });
        if sent_move {
            moved.push(tick);
        }
    }
    assert_eq!(moved, [0, 4, 8]);

    // Gone from the level: the guest is told to remove it.
    track(&mut hub, &[far, cow]);
    assert!(!hub.guests[0].tracker.is_tracking(40));
    assert!(sent(&rx).iter().any(
        |p| matches!(p, play::Clientbound::RemoveEntities(r) if r.ids.contains(&40))
    ));
}
