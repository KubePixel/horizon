//! Model data reaches a mesh job through the region captured at dispatch
//! (docs/design/mod-api/model-data.md, slice 3).
use super::mod_tint_tests::{resources, tint_values};
use super::*;
use crate::model_data::{ModelDataRegion, ModelDataStore, install_properties};
use horizon_assets::resource_source::ResourceRoot;
use mod_api::{
    BlockAndTintGetter, BlockMetadata, BlockState as ModState, BlockTintSource, ModelEntry,
    ModelProperty, ModelPropertyRegistry, ModelPropertyType, ModelValue, TintLayer,
};
use std::collections::BTreeMap;

/// Colours a leaf block by the model data the mesh job captured for it.
struct ByModelData;
impl BlockTintSource for ByModelData {
    fn color(&self, _: &ModState, _: &dyn BlockMetadata) -> u32 {
        0xFF_FFFF
    }
    fn color_in_world(
        &self,
        _: &ModState,
        _: &dyn BlockMetadata,
        level: &dyn BlockAndTintGetter,
        pos: [i32; 3],
    ) -> u32 {
        match level.model_data(pos).first() {
            Some(ModelEntry {
                value: ModelValue::Bits(bits),
                ..
            }) => 0x10_0000 | (bits & 0xFFFF),
            _ => 0x01_0101,
        }
    }
}

/// A tint source reads the data through `BlockAndTintGetter::model_data`; a block without data and
/// a job given no capture read nothing; a store write after the capture is not seen by that job.
#[test]
fn a_mesh_job_reads_the_model_data_captured_at_dispatch() {
    let Some(root) = resources() else {
        return;
    };
    let mut registry = ModelPropertyRegistry::default();
    registry
        .register(ModelProperty {
            id: "test:sides".into(),
            ty: ModelPropertyType::Bits,
            neighbour_visible: true,
        })
        .unwrap();
    let bits = |value: u32| {
        registry
            .build(vec![ModelEntry {
                property: "test:sides".into(),
                value: ModelValue::Bits(value),
            }])
            .unwrap()
    };
    install_properties(registry.clone());

    let assets = Assets::load(&root).unwrap();
    let facts = BlockFacts::load(&root, assets.registry).unwrap();
    let biomes = Biomes::load(&ResourceRoot::directory(root.clone())).unwrap();
    let render = assets
        .reload(&ResourceRoot::directory(root.clone()))
        .unwrap();
    let visibility = crate::models::load_visibility(&root, assets.registry).unwrap();
    let mut tables = MeshTables::new(&assets, &render, &facts, visibility.clone(), None).unwrap();
    let source: Arc<dyn BlockTintSource> = Arc::new(ByModelData);
    let layers = BTreeMap::from([(
        "minecraft:oak_leaves".to_string(),
        Arc::from([TintLayer::Source(source)]),
    )]);
    tables
        .apply_tint_layers(assets.registry, &layers, Some(tint_values(assets.registry)))
        .unwrap();
    let oak = assets
        .registry
        .default_state("minecraft:oak_leaves")
        .unwrap();
    let mut chunk = Chunk::empty(0, 0);
    for (x, z) in [(2, 2), (8, 8), (13, 13)] {
        chunk.set(x, MIN_Y + 5, z, oak.0);
    }
    let mut region = [[None; 3]; 3];
    region[1][1] = Some(&chunk);

    let mut store = ModelDataStore::default();
    assert!(store.set(2, MIN_Y + 5, 2, MIN_Y, Some(bits(0x1234))));
    assert!(store.set(13, MIN_Y + 5, 13, MIN_Y, Some(bits(0xABCD))));
    let captured = store.capture((0, 0, 0), MIN_Y);
    // The job's input is fixed at dispatch: a later write is for the next job.
    assert!(store.set(13, MIN_Y + 5, 13, MIN_Y, Some(bits(0x9999))));

    let colours = |data: ModelDataRegion| {
        let mut mesher = Mesher {
            nether_shading: false,
            shader_pack_lighting: false,
            separate_ao: false,
            shader_pack: false,
            looks: false,
            assets: &assets,
            render: &render,
            tables: &tables,
            biomes: &biomes,
            visibility: visibility.clone(),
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
        mesh.solid
            .iter()
            .chain(&mesh.translucent)
            .map(|v| v.color)
            .collect::<Vec<u32>>()
    };
    let has = |colours: &[u32], tint: u32| {
        let packed = pack_rgb([tint >> 16 & 255, tint >> 8 & 255, tint & 255]);
        colours.contains(&packed)
    };
    let seen = colours(captured);
    assert!(has(&seen, 0x10_1234), "the first leaf reads its data");
    assert!(
        has(&seen, 0x10_ABCD),
        "the captured value, not the later write"
    );
    assert!(!has(&seen, 0x10_9999), "a write after dispatch is not seen");
    assert!(has(&seen, 0x01_0101), "a leaf without data reads none");
    let none = colours(ModelDataRegion::default());
    assert!(
        !has(&none, 0x10_1234) && has(&none, 0x01_0101),
        "no capture, no data"
    );
}
