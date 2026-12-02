//! Opt-in permission nodes and a handler answered by the compiled guest
//! (`Registrar::register_permission_handler` across the wasm boundary).
use mod_api::*;
use std::sync::Arc;

/// The native mod whose presence turns these cases on (its test installs it).
pub const OBSERVER: &str = "wasm_permission_observer";
const FAVOURED: u128 = 0x0c;

struct Policy;
impl PermissionHandler for Policy {
    fn permission(
        &self,
        node: &PermissionNode,
        uuid: u128,
        _: Option<PlayerRef>,
        default: PermissionValue,
        _: &[PermissionContext],
    ) -> Result<PermissionValue, PermissionError> {
        Ok(match node.name.as_str() {
            "wasm_fixture.home" if uuid == FAVOURED => PermissionValue::Bool(true),
            "wasm_fixture.title" => PermissionValue::String(format!("{uuid:x}")),
            _ => default,
        })
    }
}

/// The node's own answer: ten times the player's permission level.
struct Tens;
impl PermissionResolver for Tens {
    fn resolve(
        &self,
        _: u128,
        _: Option<PlayerRef>,
        level: u8,
        _: &[PermissionContext],
    ) -> Result<PermissionValue, PermissionError> {
        Ok(PermissionValue::Int(i32::from(level) * 10))
    }
}

pub fn register(r: &mut dyn Registrar) {
    r.register_permission_node(PermissionNode::value(
        "wasm_fixture.tens",
        PermissionValue::Int(-1),
    ))
    .unwrap();
    r.register_permission_resolver("wasm_fixture.tens", PermissionKind::Int, Arc::new(Tens))
        .unwrap();
    r.register_permission_node(PermissionNode::level("wasm_fixture.home", 4))
        .unwrap();
    r.register_permission_node(PermissionNode::value(
        "wasm_fixture.title",
        PermissionValue::String("none".into()),
    ))
    .unwrap();
    r.register_permission_handler("policy", Arc::new(Policy))
        .unwrap();
}
