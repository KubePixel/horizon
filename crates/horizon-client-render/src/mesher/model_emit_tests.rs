//! Block model emitters (`register_block_model_emitters`, Fabric's
//! `FabricBlockStateModelPart.emitQuads`): a block's quads made while its section meshes, from
//! its position, beside or in place of its baked quads.
use super::mod_tint_tests::{resources, tint_values};
use super::model_emit::Emitter;
use super::*;
use horizon_assets::resource_source::ResourceRoot;
use mod_api::{BlockModelEmitter, BlockState as ModState, SectionGeometryContext, SectionQuad};
use std::collections::BTreeMap;

/// One flat quad across the block at a height read from its position: x / 16 blocks up.
struct Raised {
    keep_baked: bool,
}
impl BlockModelEmitter for Raised {
    fn emit(&self, quads: &mut dyn SectionGeometryContext, pos: [i32; 3], _: &ModState) -> bool {
        let h = pos[0] as f32 / 16.0;
        let added = quads.add(
            "minecraft:block/stone",
            SectionQuad {
                positions: [[0.0, h, 0.0], [0.0, h, 1.0], [1.0, h, 1.0], [1.0, h, 0.0]],
                uvs: [[0.0, 0.0], [0.0, 1.0], [1.0, 1.0], [1.0, 0.0]],
                color: 0xFFFF_FFFF,
                light: [15, 0],
                translucent: false,
            },
        );
        assert!(added);
        self.keep_baked
    }
}

/// The vertex positions of a section holding stone at (2, 5, 2) and (8, 5, 8), its emitter
/// `emitter` (none: the baked model only).
fn stone_mesh(emitter: Option<Raised>) -> Option<Vec<[f32; 3]>> {
    let root = resources()?;
    let assets = Assets::load(&root).unwrap();
    let facts = BlockFacts::load(&root, assets.registry).unwrap();
    let biomes = Biomes::load(&ResourceRoot::directory(root.clone())).unwrap();
    let render = assets
        .reload(&ResourceRoot::directory(root.clone()))
        .unwrap();
    let visibility = crate::models::load_visibility(&root, assets.registry).unwrap();
    let stone = assets.registry.default_state("minecraft:stone").unwrap();
    let mut chunk = Chunk::empty(0, 0);
    for (x, z) in [(2, 2), (8, 8)] {
        chunk.set(x, MIN_Y + 5, z, stone.0);
    }
    let mut region = [[None; 3]; 3];
    region[1][1] = Some(&chunk);
    let mut tables = MeshTables::new(&assets, &render, &facts, visibility.clone(), None).unwrap();
    if let Some(emitter) = emitter {
        tables.mod_tints.values = Some(tint_values(assets.registry));
        let emitter: Arc<dyn BlockModelEmitter> = Arc::new(emitter);
        let emitters = BTreeMap::from([(
            "minecraft:stone".to_string(),
            Arc::new(Emitter::new(emitter)),
        )]);
        tables.apply_block_model_emitters(assets.registry, &emitters);
    }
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
        visibility,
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
    let mesh = mesher.mesh_reusing(
        &region,
        0,
        SectionMesh::default(),
        &mut MeshScratch::default(),
    );
    Some(
        mesh.solid
            .iter()
            .chain(&mesh.translucent)
            .map(|v| v.pos)
            .collect(),
    )
}

/// The block-wide flat quad at section height `y` over the block whose lowest corner is `x, z`.
fn flat(x: f32, y: f32, z: f32) -> Vec<[f32; 3]> {
    let mut corners = vec![
        [x, y, z],
        [x, y, z + 1.0],
        [x + 1.0, y, z + 1.0],
        [x + 1.0, y, z],
    ];
    corners.sort_by(|a, b| a.partial_cmp(b).unwrap());
    corners
}

fn at_height(positions: &[[f32; 3]], y: f32) -> Vec<[f32; 3]> {
    let mut found: Vec<_> = positions.iter().copied().filter(|p| p[1] == y).collect();
    found.sort_by(|a, b| a.partial_cmp(b).unwrap());
    found
}

#[test]
fn an_emitter_adds_a_quad_whose_height_follows_the_position() {
    let Some(baked) = stone_mesh(None) else {
        return;
    };
    let emitted = stone_mesh(Some(Raised { keep_baked: true })).unwrap();
    // The block at x 2 gets its quad 2/16 up, the one at x 8 half way up: two different quads.
    assert_eq!(at_height(&emitted, 5.125), flat(2.0, 5.125, 2.0));
    assert_eq!(at_height(&emitted, 5.5), flat(8.0, 5.5, 8.0));
    assert_eq!(
        emitted.len(),
        baked.len() + 8,
        "the baked quads stay, with one emitted quad per block"
    );
}

#[test]
fn an_emitter_that_drops_the_baked_quads_draws_only_its_own() {
    let Some(baked) = stone_mesh(None) else {
        return;
    };
    assert_eq!(
        baked.len(),
        2 * 6 * 4,
        "two stone blocks show all six faces"
    );
    let mut emitted = stone_mesh(Some(Raised { keep_baked: false })).unwrap();
    emitted.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let mut want = [flat(2.0, 5.125, 2.0), flat(8.0, 5.5, 8.0)].concat();
    want.sort_by(|a, b| a.partial_cmp(b).unwrap());
    assert_eq!(emitted, want);
}
