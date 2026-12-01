#[cfg(test)]
mod tests {
    use crate::game::carrier_transfers::LiveStructure;
    use crate::game::native_entity_refs::tests::with_game;
    use horizon_client::chunk::Chunk;
    use horizon_core::nbt::{Compound, NamedTag, Tag};
    use horizon_world::carrier::contact::RigidTransform;
    use horizon_world::carrier::model::{Carrier, Cell, LocalPos};
    use mod_api::{BlockEntityPart, Hooks, ModEntry, Registrar};
    use std::sync::Arc;

    /// A counter that counts its carried ticks in `count`.
    struct Counter;
    #[mod_api::horizon_part]
    impl mod_api::BlockPart for Counter {}
    #[mod_api::horizon_part]
    impl BlockEntityPart for Counter {
        fn block_entity_carried_tick(
            &self,
            _: &mut dyn mod_api::ServerHost,
            event: &mut mod_api::BlockEntityCarriedTickEvent<'_>,
        ) {
            let count = match event.nbt.get(&"count".into()) {
                Some(Tag::Int(v)) => *v,
                _ => 0,
            };
            event.nbt.insert("count".into(), Tag::Int(count + 1));
        }
    }
    struct User;
    #[mod_api::__subscriptions]
    impl Hooks for User {
        fn register(&self, registrar: &mut dyn Registrar, _: &mod_api::RegistrationContext) {
            let kind = registrar.block_entity_type("counter").build();
            registrar.block_entity_part(&kind, Counter).unwrap();
        }
    }

    /// A structure at (0, 64, 0) carrying one counter at `count` in its local cell (1, 0, 0).
    fn carrying(dimension: &str, count: i32) -> LiveStructure {
        let data = horizon_core::nbt::write_named(
            &NamedTag {
                name: "".into(),
                tag: Tag::Compound(Compound::from([
                    ("id".into(), Tag::String("test:counter".into())),
                    ("count".into(), Tag::Int(count)),
                ])),
            },
            horizon_core::nbt::Limits::saved(),
        )
        .unwrap();
        let cell = Cell::new(LocalPos::new(1, 0, 0), "minecraft:stone", Vec::new(), Some(data)).unwrap();
        let placement =
            RigidTransform::identity_at(horizon_core::geometry::Vec3::new(0.0, 64.0, 0.0)).unwrap();
        let carrier = Carrier::new(dimension, 9, 1, 0, placement, vec![cell]).unwrap();
        let handle = mod_api::StructureRef {
            uuid: 9,
            generation: 1,
            origin: [0, 64, 0],
        };
        LiveStructure::new(handle, carrier)
    }

    fn count(live: &LiveStructure) -> i32 {
        let (named, _) = horizon_core::nbt::read_named(
            live.carrier.cells()[0].data().unwrap(),
            horizon_core::nbt::Limits::saved(),
        )
        .unwrap();
        let Tag::Compound(compound) = named.tag else {
            panic!("a compound")
        };
        match compound.get(&"count".into()) {
            Some(Tag::Int(v)) => *v,
            other => panic!("count: {other:?}"),
        }
    }

    /// The design's acceptance counter: a carried counter at 40 is 41 after one active tick, and
    /// a structure whose chunk isn't loaded is dormant and leaves it there.
    #[test]
    #[ignore = "daily"]
    fn a_carried_counter_ticks_while_resident_and_waits_while_dormant() {
        mod_platform::testing::with_mods(vec![ModEntry::new("test", Box::new(User))].into(), || {
            with_game(|game| {
                mod_api::__private::resolve_block_entity_types(["test:counter"], |_| Some(()))
                    .unwrap();
                game.options.dedicated = Some(Vec::new());
                game.world
                    .chunks
                    .insert((0, 0), Arc::new(Chunk::empty(0, 0)));
                let dimension = game.dim.id().to_owned();
                game.live_structures.push(carrying(&dimension, 40));
                game.tick_live_structures();
                assert_eq!(count(&game.live_structures[0]), 41);
                assert!(game.live_structures[0].dirty, "the change waits for the level save");
                // Its chunk unloaded: not resident, so it does not tick.
                game.world.chunks.remove(&(0, 0));
                game.tick_live_structures();
                assert_eq!(count(&game.live_structures[0]), 41);
            });
        });
    }
}
