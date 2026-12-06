//! Plain-data structure-template snapshots and transforms.
use crate::{BlockState, Compound};

/// Rotation of a template about its origin.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
#[derive(horizon_mod_api_macros::Wire)]
pub enum StructureRotation {
    /// No rotation.
    None,
    /// A clockwise quarter turn.
    Clockwise90,
    /// A half turn.
    Clockwise180,
    /// A counterclockwise quarter turn.
    Counterclockwise90,
}

/// Mirror applied before rotating a template.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
#[derive(horizon_mod_api_macros::Wire)]
pub enum StructureMirror {
    /// No mirror.
    None,
    /// Mirror north and south.
    LeftRight,
    /// Mirror east and west.
    FrontBack,
}

/// The transformed template size and blocks in vanilla placement order.
#[derive(Clone, Debug, PartialEq, Default)]
#[non_exhaustive]
#[derive(horizon_mod_api_macros::Wire)]
pub struct StructureTemplateSnapshot {
    /// Size after rotation.
    pub size: [i32; 3],
    /// Blocks in vanilla placement order.
    pub blocks: Vec<StructureTemplateBlock>,
    /// The entities the template saved (`StructureTemplate.entityInfoList`), moved and turned
    /// as `placeInWorld` places them (`StructureTemplate.transform(Vec3, ...)`), their NBT as
    /// saved. Empty for a template with none.
    pub entities: Vec<StructureTemplateEntity>,
}

/// An entity a template saved (`StructureTemplate.StructureEntityInfo`), transformed.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
#[derive(horizon_mod_api_macros::Wire)]
pub struct StructureTemplateEntity {
    /// Where the entity stands in the level.
    pub pos: [f64; 3],
    /// The block it hangs on or stands in.
    pub block_pos: [i32; 3],
    /// Its saved NBT: `id` and fields, with the saved `Pos` and rotation left as saved.
    pub nbt: Compound,
}

/// A transformed block and its optional block-entity data.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
#[derive(horizon_mod_api_macros::Wire)]
pub struct StructureTemplateBlock {
    /// Position in the level.
    pub pos: [i32; 3],
    /// Owned state, including properties, after mirroring and rotation.
    /// An unavailable mapping refuses the entire template snapshot.
    pub state: BlockState,
    /// Saved block-entity data, without its position.
    pub nbt: Option<Compound>,
}

impl StructureTemplateSnapshot {
    /// Build a snapshot from its size and blocks.
    pub fn new(size: [i32; 3], blocks: Vec<StructureTemplateBlock>) -> Self {
        Self {
            size,
            blocks,
            entities: Vec::new(),
        }
    }

    /// The same snapshot with the template's entities.
    pub fn with_entities(mut self, entities: Vec<StructureTemplateEntity>) -> Self {
        self.entities = entities;
        self
    }
}

impl StructureTemplateEntity {
    /// Build an entity snapshot.
    pub fn new(pos: [f64; 3], block_pos: [i32; 3], nbt: Compound) -> Self {
        Self {
            pos,
            block_pos,
            nbt,
        }
    }
}

impl StructureTemplateBlock {
    /// Build a block snapshot.
    pub fn new(pos: [i32; 3], state: BlockState, nbt: Option<Compound>) -> Self {
        Self { pos, state, nbt }
    }
}
