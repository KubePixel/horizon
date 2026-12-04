#![cfg(test)]
//! A block entity's part reaching its own saved data through the host during its own tick: the
//! read sees the tick's state and the host's writes so far, a host write persists (beside the
//! part's own edits of other keys, under its edits of the same key), also on an `Unchanged` reply.
use horizon_client::{
    chunk::Chunk,
    containers::{BlockEntity, ModBlockEntity},
};
use horizon_core::nbt::{Compound, Tag};
use mod_api::{BlockEntityPart, BlockEntityTickEvent, BlockPart, Hooks, Registrar, ServerHost};
use std::sync::{Arc, Mutex};

/// What each tick's part read of its own data: (before its write, after it).
static READ: Mutex<Vec<(Compound, Compound)>> = Mutex::new(Vec::new());
static TICKS: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);

struct Talk;
#[mod_api::horizon_part]
impl BlockPart for Talk {}
#[mod_api::horizon_part]
impl BlockEntityPart for Talk {
    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        let tick = TICKS.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let level = host.level("minecraft:overworld").unwrap();
        let me = host
            .block_entity(level, event.pos)
            .expect("the ticking block entity answers its own position");
        let before = me.data(host).expect("a read of its own data");
        let key = if tick == 0 { "hosted" } else { "late" };
        assert_eq!(
            me.merge_data(host, Compound::from([(key.into(), Tag::Int(tick as i32 + 1))])),
            Ok(true),
            "a host write to itself"
        );
        // A write of a key the part also edits directly: its own edit wins.
        let _ = me.merge_data(host, Compound::from([("both".into(), Tag::Int(10))]));
        let after = me.data(host).unwrap();
        READ.lock().unwrap().push((before, after));
        if tick == 0 {
            event.entity.nbt.insert("direct".into(), Tag::Int(2));
            event.entity.nbt.insert("both".into(), Tag::Int(20));
        } else {
            *event.reply = mod_api::BlockEntityTickReply::Unchanged;
        }
    }
}
struct Fixture;
#[mod_api::__subscriptions]
impl Hooks for Fixture {
    fn register(&self, registrar: &mut dyn Registrar, _: &mod_api::RegistrationContext) {
        let kind = registrar.block_entity_type("talker").blocks(&[]).build();
        registrar.block_entity_part(&kind, Talk).unwrap();
    }
}

#[test]
#[ignore = "daily"]
fn a_part_reads_and_writes_its_own_data_through_the_host_during_its_tick() {
    crate::game::in_own_process(
        "game::block_entity_tick_self_tests::a_part_reads_and_writes_its_own_data_through_the_host_during_its_tick",
        || {
            let mods: mod_api::Mods =
                vec![mod_api::ModEntry::new("row3", Box::new(Fixture))].into();
            mod_platform::testing::with_mods(mods.clone(), || {
                crate::game::api_values::install_parts(&mods).unwrap();
                mod_api::__private::mark_game_thread();
                crate::game::native_entity_refs::tests::with_game(|game| {
                    game.options.dedicated = Some(Vec::new());
                    game.world
                        .chunks
                        .insert((0, 0), Arc::new(Chunk::empty(0, 0)));
                    let pos = (1, 64, 1);
                    let stone = game
                        .pack
                        .assets
                        .registry
                        .default_state("minecraft:stone")
                        .unwrap();
                    game.world.set(pos.0, pos.1, pos.2, stone).unwrap();
                    let mut entity = ModBlockEntity::new("row3:talker".into(), Default::default());
                    entity.nbt.insert("seed".into(), Tag::Int(7));
                    game.world
                        .block_entities
                        .insert(pos, BlockEntity::Mod(Box::new(entity)));
                    let saved = |game: &crate::game::Game<'_>, key: &str| match game
                        .world
                        .block_entities
                        .get(&pos)
                    {
                        Some(BlockEntity::Mod(e)) => e.nbt.get(&key.into()).cloned(),
                        _ => panic!("the block entity is gone"),
                    };

                    // Tick 1: replies Changed with its own edits.
                    game.tick_mod_block_entity(pos);
                    {
                        let read = READ.lock().unwrap();
                        let (before, after) = &read[0];
                        assert_eq!(before.get(&"seed".into()), Some(&Tag::Int(7)));
                        assert!(before.get(&"hosted".into()).is_none());
                        assert_eq!(after.get(&"hosted".into()), Some(&Tag::Int(1)), "sees its write");
                        assert_eq!(after.get(&"seed".into()), Some(&Tag::Int(7)));
                    }
                    assert_eq!(saved(game, "seed"), Some(Tag::Int(7)), "untouched data stays");
                    assert_eq!(saved(game, "hosted"), Some(Tag::Int(1)), "the host write persists");
                    assert_eq!(saved(game, "direct"), Some(Tag::Int(2)), "the part's own edit too");
                    assert_eq!(saved(game, "both"), Some(Tag::Int(20)), "its own edit wins a shared key");

                    // Tick 2: replies Unchanged; a host write alone still persists, and the read
                    // sees what the first tick left.
                    game.tick_mod_block_entity(pos);
                    {
                        let read = READ.lock().unwrap();
                        let (before, _) = &read[1];
                        assert_eq!(before.get(&"hosted".into()), Some(&Tag::Int(1)));
                        assert_eq!(before.get(&"direct".into()), Some(&Tag::Int(2)));
                    }
                    assert_eq!(saved(game, "late"), Some(Tag::Int(2)), "persists on Unchanged");
                    assert_eq!(saved(game, "hosted"), Some(Tag::Int(1)));
                    assert_eq!(saved(game, "direct"), Some(Tag::Int(2)));
                });
            });
        },
    );
}
