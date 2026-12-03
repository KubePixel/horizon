//! Aux light (docs/design/mod-api/model-data.md, slice 7): a source of level 12 lights the padded
//! cells around it like a block light of that level, walls stop it, a source in the next chunk
//! reaches the rim by distance, removing it darkens, and the mesher's vertices pick it up.
use super::mod_tint_tests::resources;
use super::*;
use crate::model_data::ModelDataStore;
use horizon_assets::resource_source::ResourceRoot;

const Y: i32 = MIN_Y + 5;

fn block_light(pad: &Padded, x: i32, y: i32, z: i32) -> u8 {
    pad.light[pi(x, y, z)] & 15
}

#[test]
fn aux_light_falls_off_by_one_a_block_and_stops_at_walls() {
    // State 1 is solid.
    let solid = [false, true];
    let mut chunk = Chunk::empty(0, 0);
    chunk.set(9, Y, 8, 1);
    let mut region = [[None; 3]; 3];
    region[1][1] = Some(&chunk);
    let mut store = ModelDataStore::default();
    assert!(store.set_aux(8, Y, 8, MIN_Y, Some(12)));
    let data = store.capture((0, 0, 0), MIN_Y);

    let mut pad = Padded::new(&region, 0);
    let dark = pad.light.clone();
    aux_light::apply(&mut pad, &data, &solid);
    let (x, y, z) = (8, 5, 8);
    assert_eq!(block_light(&pad, x, y, z), 12, "the source's own cell");
    assert_eq!(block_light(&pad, x - 1, y, z), 11);
    assert_eq!(block_light(&pad, x, y + 2, z), 10);
    assert_eq!(
        block_light(&pad, x - 3, y + 2, z),
        7,
        "one level a block, by steps"
    );
    assert_eq!(block_light(&pad, x + 1, y, z), 0, "a solid cell takes none");
    assert_eq!(
        block_light(&pad, x + 2, y, z),
        8,
        "around the wall: four steps from the source"
    );
    // The sky nibble is untouched.
    assert!(pad.light.iter().zip(&dark).all(|(a, b)| a >> 4 == b >> 4));

    // A source in the next chunk reaches the rim by distance alone: 15 - 13 = 2 at x = 17.
    let mut far = ModelDataStore::default();
    far.set_aux(16 + 14, Y, 8, MIN_Y, Some(15));
    let mut pad = Padded::new(&region, 0);
    aux_light::apply(&mut pad, &far.capture((0, 0, 0), MIN_Y), &solid);
    assert_eq!(block_light(&pad, 17, 5, 8), 2);
    assert_eq!(
        block_light(&pad, 16, 5, 8),
        1,
        "and spreads inward from there"
    );

    // Removing the source leaves the light as it was.
    assert!(store.set_aux(8, Y, 8, MIN_Y, None));
    let mut pad = Padded::new(&region, 0);
    aux_light::apply(&mut pad, &store.capture((0, 0, 0), MIN_Y), &solid);
    assert_eq!(pad.light, dark);
}

/// A stone block's faces take the aux light of the cell they look at; with no source the same
/// mesh has none.
#[test]
fn the_mesher_lights_vertices_with_aux_light() {
    let Some(root) = resources() else {
        return;
    };
    let assets = Assets::load(&root).unwrap();
    let facts = BlockFacts::load(&root, assets.registry).unwrap();
    let biomes = Biomes::load(&ResourceRoot::directory(root.clone())).unwrap();
    let render = assets
        .reload(&ResourceRoot::directory(root.clone()))
        .unwrap();
    let visibility = crate::models::load_visibility(&root, assets.registry).unwrap();
    let tables = MeshTables::new(&assets, &render, &facts, visibility.clone(), None).unwrap();
    let stone = assets.registry.default_state("minecraft:stone").unwrap();
    let mut chunk = Chunk::empty(0, 0);
    chunk.set(8, Y, 8, stone.0);
    let mut region = [[None; 3]; 3];
    region[1][1] = Some(&chunk);
    let brightest = |data: crate::model_data::ModelDataRegion| {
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
            .map(|v| v.light >> 8)
            .max()
            .unwrap()
    };
    let mut store = ModelDataStore::default();
    assert_eq!(brightest(store.capture((0, 0, 0), MIN_Y)), 0);
    store.set_aux(10, Y, 8, MIN_Y, Some(12));
    // The face toward +x looks at (9, y, 8): level 11, in the high byte at 16x.
    assert_eq!(brightest(store.capture((0, 0, 0), MIN_Y)), 11 * 16);
}
