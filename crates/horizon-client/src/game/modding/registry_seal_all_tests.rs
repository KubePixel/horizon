#![cfg(test)]
//! A mod is told every entry of a vanilla registry when the game seals its registries, then that
//! the registry baked; a second seal clears first (`registry_entry_sealed`, `registry_baked`,
//! `registry_cleared`: `IRegistryExtension.addCallback`).
use crate::game::native_entity_refs::tests::with_game;
use mod_api::{Hooks, ModEntry};
use std::sync::{Arc, Mutex};

#[derive(Default)]
struct Told {
    /// Entries of `minecraft:block`, in the order told.
    blocks: Vec<(String, u32)>,
    /// `(kind, registry, count)` for baked and cleared, in the order told.
    events: Vec<(&'static str, String, u32)>,
}
struct Listener(Arc<Mutex<Told>>);
#[mod_api::__subscriptions]
impl Hooks for Listener {
    fn registry_entry_sealed(&self, event: &mut mod_api::RegistryEntrySealedEvent<'_>) {
        if event.registry == "minecraft:block" {
            self.0.lock().unwrap().blocks.push((event.id.into(), event.index));
        }
    }
    fn registry_baked(&self, event: &mut mod_api::RegistryBakedEvent<'_>) {
        if event.registry == "minecraft:block" || event.registry == "minecraft:item" {
            self.0
                .lock()
                .unwrap()
                .events
                .push(("baked", event.registry.into(), event.count));
        }
    }
    fn registry_cleared(&self, event: &mut mod_api::RegistryClearedEvent<'_>) {
        if event.registry == "minecraft:block" {
            self.0.lock().unwrap().events.push(("cleared", event.registry.into(), 0));
        }
    }
}

#[test]
#[ignore = "daily"]
fn a_mod_is_told_every_entry_of_a_vanilla_registry_baked_and_cleared() {
    crate::game::in_own_process(
        "game::registry_seal_all_tests::a_mod_is_told_every_entry_of_a_vanilla_registry_baked_and_cleared",
        || {
            let told = Arc::<Mutex<Told>>::default();
            let mods: mod_api::Mods =
                vec![ModEntry::new("listener", Box::new(Listener(Arc::clone(&told))))].into();
            mod_platform::testing::with_mods(mods.clone(), || {
                crate::game::api_values::install_parts(&mods).unwrap();
                with_game(|game| {
                    // The fixture's load sealed the registries once: no clear before it.
                    let (blocks, events) = {
                        let t = told.lock().unwrap();
                        (t.blocks.clone(), t.events.clone())
                    };
                    let stone = blocks.iter().find(|(id, _)| id == "minecraft:stone");
                    assert_eq!(stone.map(|(_, i)| *i), Some(1), "stone is the second block");
                    assert!(blocks.iter().any(|(id, _)| id == "minecraft:oak_planks"));
                    let listed = game.registry_entries("minecraft:block").unwrap().len() as u32;
                    assert_eq!(blocks.len() as u32, listed, "every block told once");
                    assert_eq!(
                        events.iter().filter(|e| e.0 == "cleared").count(),
                        0,
                        "{events:?}"
                    );
                    let baked = |events: &[(&str, String, u32)], registry: &str| {
                        events
                            .iter()
                            .filter(|e| e.0 == "baked" && e.1 == registry)
                            .map(|e| e.2)
                            .collect::<Vec<_>>()
                    };
                    assert_eq!(baked(&events, "minecraft:block"), vec![listed]);
                    assert!(baked(&events, "minecraft:item")[0] > 1000);

                    // A second seal clears each registry, tells its entries again and bakes.
                    told.lock().unwrap().blocks.clear();
                    told.lock().unwrap().events.clear();
                    crate::game::mods::tell_registries_sealed(&game.options.resources).unwrap();
                    let t = told.lock().unwrap();
                    assert_eq!(t.blocks.len() as u32, listed);
                    let first = t.events.iter().map(|e| e.0).collect::<Vec<_>>();
                    assert_eq!(first.first(), Some(&"cleared"), "{first:?}");
                    assert_eq!(baked(&t.events, "minecraft:block"), vec![listed]);
                });
            });
        },
    );
}
