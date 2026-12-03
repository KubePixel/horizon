//! Models picked from model data (docs/design/mod-api/model-data.md, slices 4 and 5): the
//! declarative table and the native selector choose the section's models on the mesh worker from
//! the data captured at dispatch, one evaluation per distinct data.
use super::mod_tint_tests::resources;
use super::*;
use crate::model_data::{ModelDataRegion, ModelDataStore, install_properties};
use crate::models::catalog::data_models::NativeSelector;
use horizon_assets::resource_source::ResourceRoot;
use mod_api::{
    DataCondition, DataModel, DataPart, ModelEntry, ModelProperty, ModelPropertyRegistry,
    ModelPropertyType, ModelSelector, ModelValue,
};
use std::collections::BTreeMap;
use std::sync::atomic::{AtomicUsize, Ordering};

struct World {
    assets: Assets,
    render: RenderAssets,
    tables: MeshTables,
    biomes: Biomes,
    visibility: FaceVisibility,
    registry: ModelPropertyRegistry,
    stone: BlockStateId,
    gold: BlockStateId,
    diamond: BlockStateId,
}

fn world(root: &std::path::Path) -> World {
    let mut registry = ModelPropertyRegistry::default();
    registry
        .register(ModelProperty {
            id: "test:sides".into(),
            ty: ModelPropertyType::Bits,
            neighbour_visible: true,
        })
        .unwrap();
    // The process keeps the first registry: this and `model_data_tests` register the same one.
    install_properties(registry.clone());
    let assets = Assets::load(root).unwrap();
    let facts = BlockFacts::load(root, assets.registry).unwrap();
    let biomes = Biomes::load(&ResourceRoot::directory(root.to_owned())).unwrap();
    let mut render = assets
        .reload(&ResourceRoot::directory(root.to_owned()))
        .unwrap();
    let visibility = crate::models::load_visibility(root, assets.registry).unwrap();
    let tables = MeshTables::new(&assets, &render, &facts, visibility.clone(), None).unwrap();
    let state = |name| assets.registry.default_state(name).unwrap();
    let (stone, gold, diamond) = (
        state("minecraft:stone"),
        state("minecraft:gold_block"),
        state("minecraft:diamond_block"),
    );
    // Stand-ins for baked standalone models: two blocks' own models, under mod ids.
    assert!(render.model_catalog.alias_standalone("t:gold", gold));
    assert!(render.model_catalog.alias_standalone("t:diamond", diamond));
    World {
        assets,
        render,
        tables,
        biomes,
        visibility,
        registry,
        stone,
        gold,
        diamond,
    }
}

impl World {
    fn bind(&mut self, models: &[DataModel], native: &BTreeMap<String, Arc<NativeSelector>>) {
        self.render.model_catalog.apply_data_models(
            self.assets.registry,
            &self.registry,
            models,
            native,
        );
    }

    fn bits(&self, value: u32) -> mod_api::ModelData {
        self.registry
            .build(vec![ModelEntry {
                property: "test:sides".into(),
                value: ModelValue::Bits(value),
            }])
            .unwrap()
    }

    /// The sprite layers of the vertices `blocks` mesh to, sorted and deduplicated.
    fn layers(&self, blocks: &[([i32; 2], BlockStateId)], data: ModelDataRegion) -> Vec<u16> {
        let mut chunk = Chunk::empty(0, 0);
        for ([x, z], id) in blocks {
            chunk.set(*x, MIN_Y + 5, *z, id.0);
        }
        let mut region = [[None; 3]; 3];
        region[1][1] = Some(&chunk);
        let mut mesher = Mesher {
            nether_shading: false,
            shader_pack_lighting: false,
            separate_ao: false,
            shader_pack: false,
            looks: false,
            assets: &self.assets,
            render: &self.render,
            tables: &self.tables,
            biomes: &self.biomes,
            visibility: self.visibility.clone(),
            zoom: BiomeZoom::new(0),
            blend_radius: 0,
            smooth_lighting: false,
            cutout_leaves: true,
            opaque_ice: false,
            translucent_layers: &[],
            leaf_culling: LeafCullingMode::Off,
            hidden_states: &[],
            part_tables: Default::default(),
        };
        let mut scratch = MeshScratch::default();
        scratch.set_model_data(data);
        let mesh = mesher.mesh_reusing(&region, 0, SectionMesh::default(), &mut scratch);
        let mut layers: Vec<u16> = mesh
            .solid
            .iter()
            .chain(&mesh.translucent)
            .map(|v| v.layer)
            .collect();
        layers.sort_unstable();
        layers.dedup();
        layers
    }
}

fn model(block: &str, parts: Vec<(&str, DataCondition)>) -> DataModel {
    DataModel {
        block: block.into(),
        parts: parts
            .into_iter()
            .map(|(model, when)| DataPart {
                model: model.into(),
                when,
            })
            .collect(),
    }
}

fn bit(n: u32) -> DataCondition {
    DataCondition::BitSet {
        property: "test:sides".into(),
        bit: n,
    }
}

fn set_all(w: &World, cells: &[[i32; 2]], store: &mut ModelDataStore, value: u32) {
    for [x, z] in cells {
        store.set(*x, MIN_Y + 5, *z, MIN_Y, Some(w.bits(value)));
    }
}

/// Spaced cells, so no face of one hides another's.
fn spaced() -> Vec<[i32; 2]> {
    (0..16)
        .step_by(2)
        .flat_map(|x| (0..16).step_by(2).map(move |z| [x, z]))
        .collect()
}

/// A stone block with model data draws the part its Bits select, a new update changes it, 64
/// positions with the same data evaluate once, and a block without data keeps its blockstate model.
#[test]
fn a_declarative_data_model_selects_the_part_the_data_names() {
    let Some(root) = resources() else {
        return;
    };
    let mut w = world(&root);
    let alone = |w: &World, id| w.layers(&[([4, 4], id)], ModelDataRegion::default());
    let (stone_layers, gold_layers, diamond_layers) =
        (alone(&w, w.stone), alone(&w, w.gold), alone(&w, w.diamond));
    assert!(gold_layers != diamond_layers && stone_layers != gold_layers);
    w.bind(
        &[model(
            "minecraft:stone",
            vec![("t:gold", bit(0)), ("t:diamond", bit(1))],
        )],
        &BTreeMap::new(),
    );

    let cells = spaced();
    let blocks: Vec<_> = cells.iter().map(|c| (*c, w.stone)).collect();
    let mut store = ModelDataStore::default();
    set_all(&w, &cells, &mut store, 0b01);
    let before = w.render.model_catalog.data_evaluations();
    assert_eq!(
        w.layers(&blocks, store.capture((0, 0, 0), MIN_Y)),
        gold_layers,
        "bit 0 selects the gold part"
    );
    assert_eq!(
        w.render.model_catalog.data_evaluations() - before,
        1,
        "64 positions with the same data are one evaluation"
    );
    // A new update with other data: the next job's capture draws the other part.
    set_all(&w, &cells, &mut store, 0b10);
    assert_eq!(
        w.layers(&blocks, store.capture((0, 0, 0), MIN_Y)),
        diamond_layers
    );
    set_all(&w, &cells, &mut store, 0b11);
    let both = w.layers(&blocks, store.capture((0, 0, 0), MIN_Y));
    assert!(
        gold_layers
            .iter()
            .chain(&diamond_layers)
            .all(|l| both.contains(l)),
        "both bits draw both parts"
    );
    // No data at the position, or no capture at all: the blockstate's own model.
    assert_eq!(w.layers(&blocks, ModelDataRegion::default()), stone_layers);
    // A resource load binds again: a different table changes the answer.
    w.bind(
        &[model("minecraft:stone", vec![("t:diamond", bit(0))])],
        &BTreeMap::new(),
    );
    set_all(&w, &cells, &mut store, 0b01);
    assert_eq!(
        w.layers(&blocks, store.capture((0, 0, 0), MIN_Y)),
        diamond_layers
    );
}

/// Picks diamond for bit 2 and gold otherwise, and counts its calls.
struct Pick(AtomicUsize);
impl ModelSelector for Pick {
    fn select(&self, block: &str, data: &[ModelEntry]) -> Vec<String> {
        assert_eq!(block, "minecraft:stone");
        self.0.fetch_add(1, Ordering::Relaxed);
        match data.first() {
            Some(ModelEntry {
                value: ModelValue::Bits(bits),
                ..
            }) if bits & 4 != 0 => vec!["t:diamond".into()],
            _ => vec!["t:gold".into()],
        }
    }
}

/// Panics on every call, and counts them.
struct Boom(AtomicUsize);
impl ModelSelector for Boom {
    fn select(&self, _: &str, _: &[ModelEntry]) -> Vec<String> {
        self.0.fetch_add(1, Ordering::Relaxed);
        panic!("a mod's selector failed");
    }
}

/// A native selector reads the data on the worker and names the models, asked once per distinct
/// data; one that panics is disabled, the block draws its blockstate model, and it is not asked
/// again.
#[test]
fn a_native_selector_picks_models_and_a_panicking_one_falls_back_and_is_disabled() {
    let Some(root) = resources() else {
        return;
    };
    let mut w = world(&root);
    let alone = |w: &World, id| w.layers(&[([4, 4], id)], ModelDataRegion::default());
    let (stone_layers, gold_layers, diamond_layers) =
        (alone(&w, w.stone), alone(&w, w.gold), alone(&w, w.diamond));
    let cells = spaced();
    let blocks: Vec<_> = cells.iter().map(|c| (*c, w.stone)).collect();
    let mut store = ModelDataStore::default();

    let pick = Arc::new(Pick(AtomicUsize::new(0)));
    let native = |selector: Arc<dyn ModelSelector>| {
        BTreeMap::from([(
            "minecraft:stone".to_owned(),
            Arc::new(NativeSelector::new(selector)),
        )])
    };
    w.bind(&[], &native(pick.clone()));
    set_all(&w, &cells, &mut store, 0b000);
    assert_eq!(
        w.layers(&blocks, store.capture((0, 0, 0), MIN_Y)),
        gold_layers
    );
    assert_eq!(pick.0.load(Ordering::Relaxed), 1, "64 positions, one ask");
    set_all(&w, &cells, &mut store, 0b100);
    assert_eq!(
        w.layers(&blocks, store.capture((0, 0, 0), MIN_Y)),
        diamond_layers,
        "new data, a new answer"
    );
    assert_eq!(pick.0.load(Ordering::Relaxed), 2);

    let boom = Arc::new(Boom(AtomicUsize::new(0)));
    w.bind(&[], &native(boom.clone()));
    for _ in 0..3 {
        assert_eq!(
            w.layers(&blocks, store.capture((0, 0, 0), MIN_Y)),
            stone_layers,
            "the panic falls back to the blockstate model"
        );
    }
    assert_eq!(
        boom.0.load(Ordering::Relaxed),
        1,
        "asked once, then disabled"
    );
}
