pub use world::structure_type::{
    BiomeId, ChunkPos, FoundStructure, GenerationContext, HeightmapType, NoiseBlock, NoiseColumn,
    PieceBeardifier, PieceContext, StructureError, StructurePiece, StructureRandom, StructureType,
    TerrainAdjustment,
};
mod __private {
    /// The registered structure types, for the executable to hand to the engine's
    /// `StructureRegistry` before any world opens.
    pub use crate::world::structure_type::{biome_id, structure_type_declarations};
    pub use crate::world::structure_rules::{
        disabled_structure_sets, structure_placement_declarations, structure_processor_declarations,
    };
}
pub use world::structure_rules::{
    JigsawPieceInfo, StructurePlacementContext, ProcessSettings, ProcessedBlock, ProcessedEntity,
    ProcessorLevel, StructurePlacementType, StructureProcessor,
};
