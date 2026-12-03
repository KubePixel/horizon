#![cfg(test)]
//! Model data of mod block entities (docs/design/mod-api/model-data.md, slices 2 and 3): a
//! `request_model_data_update` is answered once at the tick's end, changed data dirties exactly the
//! sections that can show it (a border position's neighbours too), equal data dirties none, the
//! entry goes with the block entity, and the section a job then meshes captures the data.
use crate::game::native_entity_refs::tests::{run_fresh_cases, with_game_role};
use horizon_client::containers::{BlockEntity, ModBlockEntity, ModBlockEntityFields};
use horizon_client::model_data::{self, cell};
use mod_api::{
    BlockEntityPart, BlockModelDataEvent, BlockPart, BlockStateModelDataEvent, BlocksEvent,
    ClientHost, DataCondition, DataModel, DataPart, Hooks, ModelEntry, ModelProperty,
    ModelPropertyType, ModelValue, RegisterDataModelsEvent, RegisterModelPropertiesEvent,
    Registrar, RegistrationContext,
};
use std::path::PathBuf;
use std::sync::atomic::{AtomicU32, AtomicUsize, Ordering};

const PIPE: &str = "model_data_probe:pipe";
/// What the probe's pipes answer with, and how many answers were asked.
static SIDES: AtomicU32 = AtomicU32::new(0);
static ASKED: AtomicUsize = AtomicUsize::new(0);

struct Pipe;
#[mod_api::horizon_part]
impl BlockPart for Pipe {}
#[mod_api::horizon_part]
impl BlockEntityPart for Pipe {
    fn block_model_data(&self, _: &dyn ClientHost, event: &mut BlockModelDataEvent<'_>) {
        ASKED.fetch_add(1, Ordering::Relaxed);
        event.data.push(ModelEntry {
            property: "model_data_probe:sides".into(),
            value: ModelValue::Bits(SIDES.load(Ordering::Relaxed)),
        });
    }
}

const PLAIN: &str = "model_data_probe:plain";

/// A block with no block entity that holds data.
struct Plain;
#[mod_api::horizon_part]
impl BlockPart for Plain {
    fn block_state_model_data(&self, _: &dyn ClientHost, event: &mut BlockStateModelDataEvent<'_>) {
        event.data.push(ModelEntry {
            property: "model_data_probe:sides".into(),
            value: ModelValue::Bits(0b1000),
        });
    }
}

struct Probe;
#[mod_api::__subscriptions]
impl Hooks for Probe {
    fn register(&self, r: &mut dyn Registrar, _: &RegistrationContext) {
        let kind = r.block_entity_type("pipe").blocks(&[PIPE]).build();
        r.block_entity_part(&kind, Pipe).unwrap();
        let plain = r.block_key(PLAIN);
        r.block_part(plain, Plain);
    }
    fn blocks(&self, _: &RegistrationContext, event: &mut BlocksEvent<'_>) {
        event
            .blocks
            .push(mod_api::Block::new(PIPE, "minecraft:stone"));
        event
            .blocks
            .push(mod_api::Block::new(PLAIN, "minecraft:stone"));
    }
    fn register_model_properties(
        &self,
        _: &RegistrationContext,
        event: &mut RegisterModelPropertiesEvent<'_>,
    ) {
        event.properties.push(ModelProperty {
            id: "model_data_probe:sides".into(),
            ty: ModelPropertyType::Bits,
            neighbour_visible: true,
        });
    }
    fn register_data_models(
        &self,
        _: &RegistrationContext,
        event: &mut RegisterDataModelsEvent<'_>,
    ) {
        let side = |model: &str, bit| DataPart {
            model: model.into(),
            when: DataCondition::BitSet {
                property: "model_data_probe:sides".into(),
                bit,
            },
        };
        event.models.push(DataModel {
            block: PIPE.into(),
            parts: vec![side(STONE, 0), side(DIRT, 1)],
        });
    }
}

const STONE: &str = "minecraft:block/stone";
const DIRT: &str = "minecraft:block/dirt";

fn prepared_root() -> PathBuf {
    let base = PathBuf::from(std::env::var_os("HORIZON_TEST_RESOURCES").unwrap());
    crate::game::mods::content_root(&base, &Default::default())
        .unwrap()
        .prepared()
        .to_path_buf()
}

#[test]
#[ignore = "daily"]
fn a_request_remeshes_the_sections_that_can_show_the_data_and_a_job_captures_it() {
    use crate::game::execution_role::ExecutionRole;
    use horizon_client::chunk::Chunk;
    if run_fresh_cases(
        "game::model_data_tests::a_request_remeshes_the_sections_that_can_show_the_data_and_a_job_captures_it",
        "HORIZON_MODEL_DATA_CHILD",
        &["game"],
    ) {
        return;
    }
    let mods: mod_api::Mods =
        vec![mod_api::ModEntry::new("model_data_probe", Box::new(Probe))].into();
    let _standalone = horizon_client::models::standalone_fixture(vec![STONE.into(), DIRT.into()]);
    mod_platform::__private::install(mods.clone());
    crate::game::api_values::install_parts(&mods).unwrap();
    crate::game::mods::register_model_properties(ExecutionRole::Client);
    assert!(
        model_data::properties().is_some(),
        "the mod's property was kept"
    );

    with_game_role(prepared_root(), ExecutionRole::Client, |game| {
        game.options.execution_role = ExecutionRole::Client;
        for (x, z) in [(0, 0), (1, 0)] {
            game.streaming
                .insert_remote(&mut game.world, Chunk::empty(x, z));
        }
        let pipe = game.pack.assets.registry.default_state(PIPE).unwrap();
        let min_y = game.world.layout().min_y();
        // Inside a section, and on the east border of chunk 0 (its neighbour chunk 1 loaded).
        let inside = [5, 70, 5];
        let border = [15, 70, 5];
        for [x, y, z] in [inside, border] {
            game.world.set(x, y, z, pipe).unwrap();
            let entity = ModBlockEntity::new(PIPE.into(), ModBlockEntityFields::default());
            game.world
                .block_entities
                .insert((x, y, z), BlockEntity::Mod(Box::new(entity)));
        }
        let read = |game: &crate::game::Game<'_>, [x, y, z]: [i32; 3]| {
            game.world.model_data.get(x, y, z, min_y).cloned()
        };
        let bits = |game: &crate::game::Game<'_>, at| match read(game, at)
            .and_then(|d| d.entries().first().map(|e| e.1.clone()))
        {
            Some(ModelValue::Bits(b)) => Some(b),
            _ => None,
        };

        // Nothing asked, nothing stored, nothing captured.
        game.world.dirty_sections.clear();
        game.flush_model_data_requests();
        assert!(!game.world.model_data.has_model_data());
        assert_eq!(game.world.dirty_sections.len(), 0);

        // Several requests in a tick are one answer; the section remeshes.
        SIDES.store(0b101, Ordering::Relaxed);
        ASKED.store(0, Ordering::Relaxed);
        for _ in 0..3 {
            game.request_model_data_update(inside);
        }
        game.flush_model_data_requests();
        assert_eq!(ASKED.load(Ordering::Relaxed), 1, "batched: one answer");
        assert_eq!(bits(game, inside), Some(0b101));
        assert_eq!(
            game.level_model_data(inside)
                .iter()
                .map(|e| (e.property.as_str(), e.value.clone()))
                .collect::<Vec<_>>(),
            [("model_data_probe:sides", ModelValue::Bits(0b101))],
            "the host read answers by property id"
        );
        assert!(game.level_model_data(border).is_empty());
        assert_eq!(game.world.dirty_sections.len(), 1, "exactly its section");

        // The catalog selects the models the stored data names: bit 0 and 2 are set, so the
        // stone part only; after the update below bits 0, 1 and 2, so stone then dirt.
        assert!(
            game.pack.render.model_catalog.has_data_selectors(),
            "the data model was bound at load"
        );
        let pick = |game: &crate::game::Game<'_>| {
            let data = game.world.model_data.get(5, 70, 5, min_y).unwrap();
            game.pack
                .render
                .model_catalog
                .data_slots(pipe, data)
                .unwrap()
        };
        let slot_of = |game: &crate::game::Game<'_>, name: &str| {
            game.pack
                .render
                .model_catalog
                .standalone_slot(name)
                .unwrap()
        };
        assert_eq!(pick(game), [slot_of(game, STONE)]);

        // The job meshing that section captures the data it was asked for.
        let section = (0, (70 - min_y) >> 4, 0);
        let region = game.world.model_data.capture(section, min_y);
        assert_eq!(
            region.get(5, 70, 5).map(|d| d.entries().len()),
            Some(1),
            "the job sees the data"
        );
        assert_eq!(
            game.world
                .model_data
                .section(section)
                .unwrap()
                .get(cell(5, 70, 5))
                .map(|d| d.entries().len()),
            Some(1)
        );

        // The same answer again: stored as is, no remesh.
        game.world.dirty_sections.clear();
        game.request_model_data_update(inside);
        game.flush_model_data_requests();
        assert_eq!(
            game.world.dirty_sections.len(),
            0,
            "equal data dirties none"
        );

        // A changed answer remeshes only that section; a border position its neighbour too.
        SIDES.store(0b111, Ordering::Relaxed);
        game.request_model_data_update(inside);
        game.flush_model_data_requests();
        assert_eq!(bits(game, inside), Some(0b111));
        assert_eq!(game.world.dirty_sections.len(), 1);
        assert_eq!(
            pick(game),
            [slot_of(game, STONE), slot_of(game, DIRT)],
            "a new update selects the parts of the new data"
        );
        game.world.dirty_sections.clear();
        game.request_model_data_update(border);
        game.flush_model_data_requests();
        assert_eq!(bits(game, border), Some(0b111));
        assert_eq!(
            game.world.dirty_sections.len(),
            2,
            "its section and the east one"
        );

        // The entry goes with its block entity: replacing the block asks again at the tick's end,
        // which finds the entity gone, and the section was dirtied by the write.
        game.world.dirty_sections.clear();
        let air = game.world.air;
        game.world
            .set(inside[0], inside[1], inside[2], air)
            .unwrap();
        game.world
            .block_entities
            .remove(&(inside[0], inside[1], inside[2]));
        game.flush_model_data_requests();
        assert_eq!(read(game, inside), None);
        assert!(
            read(game, border).is_some(),
            "the other pipe keeps its data"
        );
        assert_eq!(game.world.dirty_sections.len(), 1);
    });
}

#[test]
#[ignore = "daily"]
fn a_block_part_holds_model_data_for_a_position_with_no_block_entity() {
    use crate::game::execution_role::ExecutionRole;
    use horizon_client::chunk::Chunk;
    if run_fresh_cases(
        "game::model_data_tests::a_block_part_holds_model_data_for_a_position_with_no_block_entity",
        "HORIZON_MODEL_DATA_CHILD",
        &["game"],
    ) {
        return;
    }
    let mods: mod_api::Mods =
        vec![mod_api::ModEntry::new("model_data_probe", Box::new(Probe))].into();
    let _standalone = horizon_client::models::standalone_fixture(vec![STONE.into(), DIRT.into()]);
    mod_platform::__private::install(mods.clone());
    crate::game::api_values::install_parts(&mods).unwrap();
    crate::game::mods::register_model_properties(ExecutionRole::Client);
    with_game_role(prepared_root(), ExecutionRole::Client, |game| {
        game.options.execution_role = ExecutionRole::Client;
        game.streaming
            .insert_remote(&mut game.world, Chunk::empty(0, 0));
        let plain = game.pack.assets.registry.default_state(PLAIN).unwrap();
        let min_y = game.world.layout().min_y();
        game.world.set(5, 70, 5, plain).unwrap();
        game.world.dirty_sections.clear();
        game.request_model_data_update([5, 70, 5]);
        game.flush_model_data_requests();
        assert_eq!(
            game.level_model_data([5, 70, 5])
                .iter()
                .map(|e| e.value.clone())
                .collect::<Vec<_>>(),
            [ModelValue::Bits(0b1000)],
            "the block answered with no block entity"
        );
        assert!(game.world.model_data.get(5, 70, 5, min_y).is_some());
        assert_eq!(game.world.dirty_sections.len(), 1);
    });
}
