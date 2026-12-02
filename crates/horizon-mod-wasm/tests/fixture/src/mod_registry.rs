//! Opt-in code-declared registry from the compiled guest (`Registrar::declare_mod_registry` and
//! `register_mod_registry_entry` across the wasm boundary), as the native `chemlib` declares one.
use mod_api::*;

/// The native mod whose presence turns this case on (its test installs it).
pub const OBSERVER: &str = "wasm_mod_registry_observer";

pub fn register(r: &mut dyn Registrar) {
    r.declare_mod_registry("chemical").unwrap();
    for entry in ["wasm_fixture:water", "wasm_fixture:steam"] {
        r.register_mod_registry_entry("wasm_fixture:chemical", entry)
            .unwrap();
    }
}
