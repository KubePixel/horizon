#![cfg(test)]
//! `tags_changed`: the tags a reload changed, per registry (`IHolderSet.addInvalidationListener`).
use crate::game::native_entity_refs::tests::with_game;
use mod_api::{Hooks, HostSide, ModEntry, TagsChangedEvent, TagsUpdateCause};
use std::sync::{Arc, Mutex};

type Heard = Arc<Mutex<Vec<(String, Vec<String>)>>>;
struct Listener(Heard);
#[mod_api::__subscriptions]
impl Hooks for Listener {
    fn tags_changed(&self, _: HostSide<'_>, event: &mut TagsChangedEvent<'_>) {
        self.0
            .lock()
            .unwrap()
            .push((event.registry.to_owned(), event.tags.to_vec()));
    }
}

/// The first announcement lists every tag, an unchanged one nothing, and a tag that differs from
/// the last announcement only itself.
#[test]
#[ignore = "daily"]
fn a_listener_hears_which_tags_changed_per_registry() {
    let heard = Heard::default();
    let mods: mod_api::Mods = vec![ModEntry::new("tags", Box::new(Listener(heard.clone())))].into();
    mod_platform::testing::with_mods(mods.clone(), || {
        crate::game::api_values::install_parts(&mods).unwrap();
        with_game(|game| {
            let cause = TagsUpdateCause::ServerDataLoad { reload: false };
            game.announce_tags_changed(cause);
            let first = std::mem::take(&mut *heard.lock().unwrap());
            let block = first.iter().find(|(r, _)| r == "minecraft:block").unwrap();
            assert!(block.1.contains(&"minecraft:logs".to_owned()));
            assert!(first.iter().any(|(r, _)| r == "minecraft:item"));
            game.announce_tags_changed(cause);
            assert!(heard.lock().unwrap().is_empty(), "nothing changed");
            // The logs tag held something else last time.
            game.tag_snapshots[0].as_mut().unwrap()[0]
                .1
                .get_mut("minecraft:logs")
                .unwrap()
                .insert("test:stump".into());
            game.announce_tags_changed(cause);
            assert_eq!(
                *heard.lock().unwrap(),
                vec![(
                    "minecraft:block".to_owned(),
                    vec!["minecraft:logs".to_owned()]
                )]
            );
        });
    });
}
