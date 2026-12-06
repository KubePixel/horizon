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
    /// Makes dirt's block entity tick, and gives it no carried tick.
    struct Ticker;
    #[mod_api::horizon_part]
    impl mod_api::BlockPart for Ticker {}
    #[mod_api::horizon_part]
    impl BlockEntityPart for Ticker {
        fn block_entity_ticks(&self, _: &dyn mod_api::Host, event: &mut mod_api::BlockEntityTicksEvent<'_>) {
            event.ticks = event.ticks || event.block == "minecraft:dirt";
        }
    }
    struct User;
    #[mod_api::__subscriptions]
    impl Hooks for User {
        fn register(&self, registrar: &mut dyn Registrar, _: &mod_api::RegistrationContext) {
            let kind = registrar.block_entity_type("counter").build();
            registrar.block_entity_part(&kind, Counter).unwrap();
            let ticker = registrar.block_entity_type("ticker").blocks(&["minecraft:dirt"]).build();
            registrar.block_entity_part(&ticker, Ticker).unwrap();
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
            lifted_origin: [0, 64, 0],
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

    /// A world fixture the carrier store opens in: a data folder and a current `level.dat`.
    fn world_root(name: &str) -> std::path::PathBuf {
        let root = std::env::temp_dir().join(format!("horizon-carried-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join("data")).unwrap();
        let mut data = Compound::new();
        data.insert("DataVersion".into(), Tag::Int(horizon_world::DATA_VERSION));
        crate::save::write_dat(
            &root.join("level.dat"),
            Tag::compound([("Data", Tag::Compound(data))]),
        )
        .unwrap();
        root
    }

    /// A counter in the world rides a structure (its type ticks while carried), ticks there, and
    /// its structure lands; a mod block entity whose type doesn't tick while carried still
    /// refuses.
    #[test]
    #[ignore = "daily"]
    fn a_counter_is_lifted_ticked_and_its_structure_lands() {
        mod_platform::testing::with_mods(vec![ModEntry::new("test", Box::new(User))].into(), || {
            with_game(|game| {
                mod_api::__private::resolve_block_entity_types(
                    ["test:counter", "test:other", "test:ticker"],
                    |_| Some(()),
                )
                .unwrap();
                game.options.dedicated = Some(Vec::new());
                let root = world_root("counter");
                game.world_root = root.clone();
                game.world.carrier_data_existed_at_open = true;
                game.save = Arc::new(horizon_client::save::SaveDir::new(
                    root.join("dimensions/minecraft/overworld"),
                    horizon_client::save::LevelShape::OVERWORLD,
                ));
                game.world
                    .chunks
                    .insert((0, 0), Arc::new(Chunk::empty(0, 0)));
                let stone = game.pack.assets.registry.default_state("minecraft:stone").unwrap();
                let entity = |id: &str, count: i32| {
                    horizon_client::chunk::block_entity::BlockEntity::Mod(Box::new(
                        horizon_client::containers::ModBlockEntity::new(
                            id.into(),
                            horizon_client::containers::ModBlockEntityFields {
                                nbt: Compound::from([("count".into(), Tag::Int(count))]),
                                ..Default::default()
                            },
                        ),
                    ))
                };
                let dirt = game.pack.assets.registry.default_state("minecraft:dirt").unwrap();
                game.world.set(2, 64, 2, dirt).unwrap();
                game.world.block_entities.insert((2, 64, 2), entity("test:other", 1));
                let level = game.level(game.dim.id()).unwrap();
                // Its block ticks and its type has no carried-tick Part: refused.
                assert_eq!(
                    game.level_assemble_structure(level, &[[2, 64, 2]]),
                    Err(mod_api::StructureRefusal::Unsupported { pos: [2, 64, 2] })
                );
                game.world.set(1, 64, 1, stone).unwrap();
                game.world.block_entities.insert((1, 64, 1), entity("test:counter", 40));
                let lifted = game.level_assemble_structure(level, &[[1, 64, 1]]).unwrap();
                assert!(!game.world.block_entities.contains_key(&(1, 64, 1)));
                game.tick_live_structures();
                game.tick_live_structures();
                assert_eq!(count(&game.live_structures[0]), 42);
                // Read and written through the level: the cell keeps its type, the record is
                // marked for the save, and a cell without a block entity refuses.
                let read = game.level_structure_cell_data(level, lifted, [0, 0, 0]).unwrap();
                assert_eq!(read.get(&"count".into()), Some(&Tag::Int(42)));
                let written = Compound::from([
                    ("id".into(), Tag::String("test:other".into())),
                    ("count".into(), Tag::Int(42)),
                ]);
                game.live_structures[0].dirty = false;
                game.level_set_structure_cell_data(level, lifted, [0, 0, 0], written)
                    .unwrap();
                assert!(game.live_structures[0].dirty);
                let read = game.level_structure_cell_data(level, lifted, [0, 0, 0]).unwrap();
                assert_eq!(read.get(&"id".into()), Some(&Tag::String("test:counter".into())));
                assert_eq!(
                    game.level_set_structure_cell_data(level, lifted, [5, 0, 0], Compound::new()),
                    Err(mod_api::StructureRefusal::Unsupported { pos: [5, 0, 0] })
                );
                assert_eq!(game.level_structure_cell_data(level, lifted, [5, 0, 0]), None);
                // Landing reads the structure's file, so what the counter counted is written there
                // first, even by a landing that then refuses (its cell is occupied).
                game.world.set(1, 64, 1, stone).unwrap();
                assert_eq!(
                    game.level_disassemble_structure(level, lifted, lifted.origin),
                    Err(mod_api::StructureRefusal::Occupied { pos: [1, 64, 1] })
                );
                game.live_structures.clear();
                game.index_live_structures();
                assert_eq!(count(&game.live_structures[0]), 42, "read back from its file");
                let air = game.pack.assets.registry.default_state("minecraft:air").unwrap();
                game.world.set(1, 64, 1, air).unwrap();
                game.level_disassemble_structure(level, lifted, lifted.origin).unwrap();
                assert!(game.live_structures.is_empty());
                // A type whose block declares no tick is plain data: carried with no Part.
                game.world.set(3, 64, 3, stone).unwrap();
                game.world.block_entities.insert((3, 64, 3), entity("test:other", 7));
                let plain = game.level_assemble_structure(level, &[[3, 64, 3]]).unwrap();
                let read = game.level_structure_cell_data(level, plain, [0, 0, 0]).unwrap();
                assert_eq!(read.get(&"id".into()), Some(&Tag::String("test:other".into())));
                assert_eq!(read.get(&"count".into()), Some(&Tag::Int(7)));
                // shortcut: the landed block entity itself isn't checked here; the test's type is
                // bound to stone only by its Part, not in the content's block entity table, so it
                // doesn't decode back onto stone. A mod's type bound to its own block does.
                let _ = std::fs::remove_dir_all(&root);
            });
        });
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
