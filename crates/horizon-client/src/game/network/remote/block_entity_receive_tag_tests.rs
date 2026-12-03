//! A mod block entity part takes over the merge of an arriving tag (`block_entity_receive_tag`).
use super::*;
use crate::game::native_entity_refs::tests::{run_fresh_cases, with_client_game};
use horizon_core::nbt::Compound;
use mod_api::{BlockEntityPart, BlockPart, Hooks, Registrar};

struct Taker;
#[mod_api::horizon_part]
impl BlockPart for Taker {}
#[mod_api::horizon_part]
impl BlockEntityPart for Taker {
    fn block_entity_receive_tag(
        &self,
        event: &mut mod_api::BlockEntityReceiveTagEvent<'_>,
    ) -> Option<Compound> {
        let Some(Tag::String(mode)) = event.tag.get(&"mode".into()) else {
            return None;
        };
        match mode.to_string().unwrap().as_str() {
            "replace" => Some(event.tag.clone()),
            "ignore" => Some(event.entity.nbt.clone()),
            "sum" => {
                let count = |c: &Compound| match c.get(&"count".into()) {
                    Some(Tag::Int(n)) => *n,
                    _ => 0,
                };
                Some([("count".into(), Tag::Int(count(&event.entity.nbt) + count(event.tag)))].into())
            }
            _ => None,
        }
    }
}
struct TestMod;
#[mod_api::__subscriptions]
impl Hooks for TestMod {
    fn register(&self, r: &mut dyn Registrar, _: &mod_api::RegistrationContext) {
        let kind = r.block_entity_type("taker").blocks(&[]).build();
        r.block_entity_part(&kind, Taker).unwrap();
    }
}

#[test]
#[ignore = "daily"]
fn a_part_decides_what_an_arriving_tag_makes_of_the_entity() {
    if run_fresh_cases(
        "game::remote::block_entity_receive_tag_tests::a_part_decides_what_an_arriving_tag_makes_of_the_entity",
        "HORIZON_RECEIVE_TAG_CHILD",
        &["receive"],
    ) {
        return;
    }
    let mods: mod_api::Mods = vec![mod_api::ModEntry::new("take", Box::new(TestMod))].into();
    mod_platform::testing::with_mods(mods.clone(), || {
        crate::game::api_values::install_parts(&mods).unwrap();
        horizon_client::block_entity_types::install(
            horizon_client::block_entity_types::BlockEntityTypes::new(
                [("minecraft:stone".into(), "take:taker".into())].into(),
                vec!["take:taker".into()],
            ),
        )
        .unwrap();
        with_client_game(|game| {
            let (pipe, _server) = horizon_protocol::connection::Pipe::pair();
            game.connect_local(pipe, "Take").unwrap();
            game.remote.as_mut().unwrap().logged_in = true;
            Arc::make_mut(&mut game.remote.as_mut().unwrap().builtin)
                .registries
                .insert(
                    "minecraft:block_entity_type".into(),
                    horizon_protocol::registry::Ids::from_names(vec!["take:taker".into()]),
                );
            use mod_api::BlockEntityDataSource::{Chunk, UpdatePacket};
            let stone = game
                .pack
                .assets
                .registry
                .default_state("minecraft:stone")
                .unwrap();
            let mut column = horizon_client::chunk::Chunk::empty(0, 0);
            column.set(1, 64, 1, stone.0);
            let packet = horizon_protocol::packets::play::LevelChunkWithLight {
                x: 0,
                z: 0,
                chunk: horizon_protocol::chunk::ChunkData {
                    heightmaps: Vec::new(),
                    buffer: Vec::new(),
                    block_entities: vec![horizon_protocol::chunk::BlockEntityInfo {
                        packed_xz: 0x11,
                        y: 64,
                        kind: 0,
                        tag: Tag::Compound([("count".into(), Tag::Int(1))].into()),
                    }],
                },
                light: horizon_protocol::chunk::LightData {
                    sky_mask: Vec::new(),
                    block_mask: Vec::new(),
                    empty_sky_mask: Vec::new(),
                    empty_block_mask: Vec::new(),
                    sky: Vec::new(),
                    block: Vec::new(),
                },
            };
            let format = game.remote.as_ref().unwrap().chunk_format.clone();
            game.remote_chunk(&packet, Some((&format, Ok(column))));
            let nbt = |game: &Game| match game.world.block_entities.get(&(1, 64, 1)) {
                Some(BlockEntity::Mod(m)) => m.nbt.clone(),
                _ => panic!("no mod block entity"),
            };
            let send = |game: &mut Game, source, fields: &[(&str, Tag)]| {
                let tag = Tag::Compound(fields.iter().map(|(k, v)| ((*k).into(), v.clone())).collect());
                game.remote_block_entity_data([1, 64, 1], 0, source, &tag);
            };
            let text = |s: &str| Tag::String(s.into());
            // No mode: the engine merges, and the chunk's tag arrived the same way.
            assert_eq!(nbt(game).get(&"count".into()), Some(&Tag::Int(1)));
            send(game, UpdatePacket, &[("count", Tag::Int(2)), ("name", text("a"))]);
            assert_eq!(nbt(game).get(&"count".into()), Some(&Tag::Int(2)));
            assert_eq!(nbt(game).get(&"name".into()), Some(&text("a")));
            // The part's own merge replaces the data.
            send(game, UpdatePacket, &[("mode", text("sum")), ("count", Tag::Int(5))]);
            assert_eq!(nbt(game), [("count".into(), Tag::Int(7))].into());
            // Ignoring leaves the data as it was.
            send(game, UpdatePacket, &[("mode", text("ignore")), ("count", Tag::Int(99))]);
            assert_eq!(nbt(game), [("count".into(), Tag::Int(7))].into());
            // Replacing makes the tag the data, from a chunk's tag too.
            send(game, Chunk, &[("mode", text("replace")), ("other", Tag::Int(1))]);
            assert_eq!(
                nbt(game),
                [("mode".into(), text("replace")), ("other".into(), Tag::Int(1))].into()
            );
        });
    });
}
