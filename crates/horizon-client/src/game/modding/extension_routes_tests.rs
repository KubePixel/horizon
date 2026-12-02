//! Routes that answer NeoForge extension methods: a level's description and its session data.
use crate::game::native_entity_refs::tests::with_game;
use mod_api::{AttachmentType, Host};

/// A level attachment with no codec is never saved or synced: NeoForge's `getSessionData`.
static SESSION: AttachmentType<i32> = AttachmentType {
    namespace: "test",
    name: "session",
    default: || 0,
    codec: None,
    copy_on_death: false,
    sync: false,
};

#[test]
#[ignore = "daily"]
fn a_level_names_itself_by_a_dimension_translation_key() {
    with_game(|game| {
        let level = game.level("minecraft:overworld").unwrap();
        assert_eq!(
            level.description_key(game).as_deref(),
            Some("dimension.minecraft.overworld")
        );
        assert!(level.description(game).is_some());
        let stale = mod_api::LevelRef::new(
            mod_api::WorldEpoch::new(level.epoch().get() + 1),
            level.dimension(),
        );
        assert_eq!(stale.description_key(game), None);
    });
}

#[test]
#[ignore = "daily"]
fn a_codecless_level_attachment_holds_session_data() {
    with_game(|game| {
        let host: &mut dyn Host = game;
        SESSION
            .set(host.attachments(), mod_api::Holder::Level, 7)
            .unwrap();
        assert_eq!(
            SESSION.get(host.attachments(), mod_api::Holder::Level),
            Ok(7)
        );
    });
}
