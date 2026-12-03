//! Opt-in client model data from the compiled guest (docs/design/mod-api/model-data.md, slice 9):
//! a pipe block whose block entity answers `block_model_data` (its sides from its first data
//! slot) and `block_aux_light` (its second), a declared property, a declarative data model, a
//! face-hiding rule, and a break sound hook that calls `request_model_data_update` and reads
//! `level_model_data` back through the client host, and `block_dynamic_tint_values` (slice 10): the
//! client-thread tint list of a wasm part, `TINT_BASE | y` for a block at height `y`.
use mod_api::*;

/// The native mod whose presence turns this case on (its test installs it).
pub const OBSERVER: &str = "wasm_model_data_observer";

pub const PIPE: &str = "wasm_fixture:pipe";
pub const SIDES: &str = "wasm_fixture:sides";
pub const STONE: &str = "minecraft:block/stone";
pub const DIRT: &str = "minecraft:block/dirt";
/// The colour the guest's tint list starts from; the block's height is added to it.
pub const TINT_BASE: u32 = 0x12_3400;

pub fn blocks(event: &mut BlocksEvent<'_>) {
    event
        .blocks
        .push(Block::new(PIPE, "minecraft:stone").with_item(false));
}

pub fn properties(event: &mut RegisterModelPropertiesEvent<'_>) {
    event.properties.push(ModelProperty {
        id: SIDES.into(),
        ty: ModelPropertyType::Bits,
        neighbour_visible: true,
    });
}

pub fn data_models(event: &mut RegisterDataModelsEvent<'_>) {
    let side = |model: &str, bit| DataPart {
        model: model.into(),
        when: DataCondition::BitSet {
            property: SIDES.into(),
            bit,
        },
    };
    event.models.push(DataModel {
        block: PIPE.into(),
        parts: vec![side(STONE, 0), side(DIRT, 1)],
    });
}

pub fn face_hiding(event: &mut RegisterFaceHidingEvent<'_>) {
    event.rules.push(FaceHidingRule {
        block: PIPE.into(),
        hides: vec![PIPE.into()],
        sides: 0b11_0000,
        accepts_external: true,
    });
}

struct Pipe;
#[mod_api::horizon_part]
impl BlockPart for Pipe {
    /// The dynamic tint values a wasm part gives on the client thread: one colour, by height.
    fn block_dynamic_tint_values(
        &self,
        _: &dyn ClientHost,
        event: &mut BlockDynamicTintValuesEvent<'_>,
    ) {
        event.values.push(TINT_BASE | event.pos.y as u32 & 0xFF);
    }

    /// Asks for a new answer and checks the client host's read of the stored data (the data is
    /// from the answer before this one, since the new one comes at the tick's end): its sides
    /// equal what the entity's first slot said at the last answer or nothing before one.
    fn play_break_sound(&self, host: &mut dyn ClientHost, event: &mut PlayBreakSoundEvent) -> Flow {
        let pos = [event.pos.x, event.pos.y, event.pos.z];
        let stored = host.level_model_data(pos);
        assert!(
            stored.iter().all(|entry| entry.property == SIDES),
            "{stored:?}"
        );
        host.request_model_data_update(pos);
        Flow::Continue
    }
}
#[mod_api::horizon_part]
impl BlockEntityPart for Pipe {
    fn block_model_data(&self, _: &dyn ClientHost, event: &mut BlockModelDataEvent<'_>) {
        event.data.push(ModelEntry {
            property: SIDES.into(),
            value: ModelValue::Bits(event.entity.data[0] as u32),
        });
    }

    fn block_aux_light(
        &self,
        _: &dyn ClientHost,
        event: &mut BlockAuxLightEvent<'_>,
    ) -> Option<u8> {
        Some(event.entity.data[1] as u8)
    }
}

pub fn register(r: &mut dyn Registrar) {
    let kind = r.block_entity_type("pipe").blocks(&[PIPE]).build();
    r.block_entity_part(&kind, Pipe).unwrap();
}
