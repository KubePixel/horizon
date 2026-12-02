//! Moving structures (carriers) a mod lifts out of a server level's blocks, and why a lift or a
//! landing was refused (`docs/design/mod-api/moving-structures.md`, slice 9's first handles).

/// A moving structure a mod assembled from a level's blocks with `level.assemble_structure`.
/// The blocks and their block entities belong to the structure until it is disassembled; the
/// handle is plain data and stays valid across ticks until that happens.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, horizon_mod_api_macros::Wire)]
pub struct StructureRef {
    /// The structure's id, fixed for its life.
    pub uuid: u128,
    /// Which assembly under that id this handle names; a disassembled structure's handle is
    /// refused afterwards as [`StructureRefusal::UnknownStructure`].
    pub generation: u32,
    /// Where the structure's local origin was in the world when it was assembled: the minimum
    /// corner of the selection on each axis. Disassembling at this origin puts every block
    /// back where it was.
    pub origin: [i32; 3],
}

/// Where a ray met a moving structure's blocks (`level.clip_structures`): the structure, the
/// local cell whose block it hit, the face it entered in world space and the hit point.
#[derive(Clone, Copy, Debug, PartialEq, horizon_mod_api_macros::Wire)]
// exhaustive: the game builds it with a literal; mods only read it
pub struct StructureHit {
    /// The structure hit.
    pub structure: StructureRef,
    /// The hit block's local cell: its offset from the structure's local origin.
    pub local: [i32; 3],
    /// The face the ray entered, turned into world space and snapped to the nearest direction.
    pub face: crate::BlockFace,
    /// The exact hit point in world space.
    pub location: [f64; 3],
}

/// Why `level.assemble_structure` or `level.disassemble_structure` changed nothing: every
/// refusal is whole, checked before any block moves, and leaves the level and the structure
/// as they were.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
#[derive(horizon_mod_api_macros::Wire)]
pub enum StructureRefusal {
    /// The level handle belongs to an earlier open of the world, or the level is gone.
    Stale,
    /// The call was made on a client; structures are moved by the server.
    Client,
    /// The level is not the one in place, the one being ticked; only that one is written.
    NotInPlace,
    /// The selection holds no cells.
    Empty,
    /// The selection holds more cells than one structure may.
    TooManyCells {
        /// The cells the selection holds.
        asked: u32,
        /// The most cells one structure may hold.
        max: u32,
    },
    /// A cell is not loaded, outside the level's height, or locked (spawn protection, another
    /// transfer).
    NotLoaded {
        /// The first such cell.
        pos: [i32; 3],
    },
    /// A cell holds air, or a block entity structures cannot carry yet (one that ticks, or one
    /// only saved, not live).
    Unsupported {
        /// The first such cell.
        pos: [i32; 3],
    },
    /// The selection spans more blocks on an axis than a structure's local coordinates hold
    /// (256), covers more chunk columns than a structure may keep resident (64), or a landing
    /// position overflows.
    TooLarge,
    /// A landing cell is neither air nor a replaceable block without a block entity.
    Occupied {
        /// The first such cell.
        pos: [i32; 3],
    },
    /// No live structure has this id and generation: it was disassembled, or never existed.
    UnknownStructure,
    /// The structure lives in another level than the one named; it lands only in the level it
    /// was assembled from.
    OtherLevel,
    /// The transfer could not run: the selection repeats a cell, a cell changed while the
    /// transfer checked it, or the world's structure files could not be written or read. A
    /// write failure after the transfer started stops the server as a failed save does; the
    /// next open of the world finishes or undoes the operation, so no block is lost or doubled.
    Failed,
}

impl crate::NoBackend for StructureRefusal {
    fn no_backend() -> Self {
        Self::Stale
    }
}
