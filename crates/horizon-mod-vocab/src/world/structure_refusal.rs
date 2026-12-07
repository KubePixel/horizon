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
    ///
    /// The handle the game gives a carried tick (`block_entity_carried_tick`) and the one a
    /// move leaves current carries where the structure stands now instead: its translation
    /// floored. [`StructureRef::lifted_origin`] is the one that stays.
    pub origin: [i32; 3],
    /// Where the structure's local origin was when it was assembled (or, for a handle the game
    /// rebuilt after the world was reopened, where it stood at that open: the structure file
    /// keeps no assembly position). Moves and turns leave it alone, so a landing at
    /// `lifted_origin + shift` is a shift from where the blocks were lifted, whichever handle
    /// of the structure a mod holds. `level_transfer_structure` sets it to the new origin.
    pub lifted_origin: [i32; 3],
}

/// A moving structure's placement now (`level.structure_pose`): a local point `p` stands at
/// `translation + pivot + R(rotation) * (p - pivot)` in the world, with a local point being
/// a cell's offset from the structure's local origin (a cell's centre is its offset plus 0.5).
#[derive(Clone, Copy, Debug, PartialEq, horizon_mod_api_macros::Wire)]
// exhaustive: the game builds it with a literal; mods only read it
pub struct StructurePose {
    /// Where the structure's local origin stands in the world while it is not turned.
    pub translation: [f64; 3],
    /// The turn as a unit quaternion `[w, x, y, z]`, with the first nonzero component not
    /// negative. `[1, 0, 0, 0]` is no turn.
    pub rotation: [f64; 4],
    /// The point the structure turns about, in local coordinates: its world point is
    /// `translation + pivot`.
    pub pivot: [f64; 3],
}

/// What stopped a structure step short (`level.move_structure_detailed`,
/// `level.rotate_structure_detailed`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, horizon_mod_api_macros::Wire)]
#[non_exhaustive]
pub enum StructureBlocker {
    /// A world block the structure's blocks met: the first contact of the step.
    Block([i32; 3]),
    /// An entity that held it. Reserved: a structure pushes the entities in its way along its
    /// step (a rider goes with it), so no step is stopped by one today.
    Entity(crate::EntityRef),
}

/// The outcome of one structure step: how far it went and what stopped it.
#[derive(Clone, Copy, Debug, PartialEq, horizon_mod_api_macros::Wire)]
// exhaustive: the game builds it with a literal; mods only read it
pub struct StructureMove {
    /// The fraction of the step taken, `0.0..=1.0`; 1.0 when nothing was in the way.
    pub fraction: f64,
    /// What stopped it when `fraction` is under 1.0; None for a whole step.
    pub blocker: Option<StructureBlocker>,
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
/// as they were. `level.generate_structure` (placing a registry structure such as a village)
/// uses the same refusals: `Stale`, `Client`, `NotInPlace`, and `UnknownStructure` for a
/// structure id the level's registry does not have.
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
    /// A cell holds air, or a block entity structures cannot carry yet (one that ticks without a
    /// `block_entity_carried_tick` Part, or one only saved, not live).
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
    /// For `level.generate_structure`: no structure of that id is in the level's registry.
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

impl From<crate::BlockStateError> for StructureRefusal {
    /// A block state the registry doesn't know is a transfer that could not run.
    fn from(_: crate::BlockStateError) -> Self {
        Self::Failed
    }
}
impl crate::NoBackend for StructureRefusal {
    fn no_backend() -> Self {
        Self::Stale
    }
}
