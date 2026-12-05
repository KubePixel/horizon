//! Render data mods attach at extraction (`ExtractLevelRenderStateEvent`,
//! `RegisterRenderStateModifiersEvent`) is read by the same frame's draws.
use super::Game;
use horizon_client::mesher::Vertex;
use mod_api::Hooks;
use std::sync::{Arc, Mutex};

/// What the draw hook read: (entity id, its data, the level's data).
type Read = Vec<(u32, Option<i64>, Option<String>)>;

struct Probe(Arc<Mutex<Read>>);

#[mod_api::__subscriptions]
impl Hooks for Probe {
    fn extract_level_render_state(
        &self,
        _: &dyn mod_api::ClientHost,
        event: &mut mod_api::ExtractLevelRenderStateEvent<'_>,
    ) {
        event.data.set("probe:sky", "red".to_string());
    }
    fn extract_entity_render_state(
        &self,
        _: &dyn mod_api::ClientHost,
        event: &mut mod_api::ExtractEntityRenderStateEvent<'_>,
    ) {
        event.data.set("probe:id", i64::from(event.entity.id) * 2);
    }
    fn render_living_pre(
        &self,
        _: &dyn mod_api::ClientHost,
        event: &mut mod_api::RenderLivingPreEvent<'_>,
    ) -> mod_api::Flow {
        let own = match event.draw.render_data("probe:id") {
            Some(mod_api::RenderValue::Int(v)) => Some(v),
            _ => None,
        };
        let level = match event.draw.level_render_data("probe:sky") {
            Some(mod_api::RenderValue::Text(v)) => Some(v),
            _ => None,
        };
        self.0.lock().unwrap().push((event.entity.id, own, level));
        mod_api::Flow::Continue
    }
}

#[test]
#[ignore = "daily"]
fn data_set_at_extraction_is_read_by_the_same_frames_draw() {
    let read: Arc<Mutex<Read>> = Arc::default();
    let mods = vec![mod_api::ModEntry::new(
        "probe",
        Box::new(Probe(read.clone())),
    )]
    .into();
    mod_platform::testing::with_mods(mods, || {
        super::native_entity_refs::tests::with_client_game(|game: &mut Game<'_>| {
            game.mobs.clear();
            let kind = game
                .res
                .mob_types()
                .get("minecraft:zombie")
                .unwrap()
                .clone();
            let at = horizon_core::geometry::Vec3::new(0.5, 64.0, 0.5);
            game.mobs
                .push(horizon_client::mobs::Mob::new(91, kind, at, 0.0));
            let camera = glam::DVec3::new(0.5, 64.0, -4.5);
            game.extract_level_render_state(camera.to_array(), 1.0);
            game.prepare_entity_culling(glam::DVec3::ZERO);
            let mut out: Vec<Vertex> = Vec::new();
            game.mob_geometry(camera, 1.0, &mut out);
        });
    });
    assert_eq!(
        *read.lock().unwrap(),
        [(91, Some(182), Some("red".to_string()))]
    );
}

/// The typed reads (`getRenderData`, `getRenderDataOrThrow`, `getRenderDataOrDefault` with a
/// `ContextKey`) answer from what the extraction stored, and what a mod computes from them is what
/// the same frame's draw reads back.
struct Typed(Arc<Mutex<Vec<Option<String>>>>);

const GLOW: mod_api::RenderKey<f32> = mod_api::RenderKey::new("typed:glow");
const MISSING: mod_api::RenderKey<i32> = mod_api::RenderKey::new("typed:missing");

#[mod_api::__subscriptions]
impl Hooks for Typed {
    fn extract_level_render_state(
        &self,
        _: &dyn mod_api::ClientHost,
        event: &mut mod_api::ExtractLevelRenderStateEvent<'_>,
    ) {
        event.data.set_key(GLOW, 0.5);
        let summary = format!(
            "{:?}|{:?}|{}|{}",
            event.data.get_key(GLOW),
            event.data.get_key(MISSING),
            event.data.get_key_or_throw(GLOW),
            event.data.get_key_or(MISSING, -1),
        );
        event.data.set("typed:summary", summary);
    }
    fn render_living_pre(
        &self,
        _: &dyn mod_api::ClientHost,
        event: &mut mod_api::RenderLivingPreEvent<'_>,
    ) -> mod_api::Flow {
        let text = match event.draw.level_render_data("typed:summary") {
            Some(mod_api::RenderValue::Text(v)) => Some(v),
            _ => None,
        };
        self.0.lock().unwrap().push(text);
        mod_api::Flow::Continue
    }
}

#[test]
#[ignore = "daily"]
fn typed_render_data_reads_feed_what_the_frames_draw_reads() {
    let read: Arc<Mutex<Vec<Option<String>>>> = Arc::default();
    let mods = vec![mod_api::ModEntry::new("typed", Box::new(Typed(read.clone())))].into();
    mod_platform::testing::with_mods(mods, || {
        super::native_entity_refs::tests::with_client_game(|game: &mut Game<'_>| {
            game.mobs.clear();
            let kind = game.res.mob_types().get("minecraft:zombie").unwrap().clone();
            let at = horizon_core::geometry::Vec3::new(0.5, 64.0, 0.5);
            game.mobs.push(horizon_client::mobs::Mob::new(92, kind, at, 0.0));
            let camera = glam::DVec3::new(0.5, 64.0, -4.5);
            game.extract_level_render_state(camera.to_array(), 1.0);
            game.prepare_entity_culling(glam::DVec3::ZERO);
            let mut out: Vec<Vertex> = Vec::new();
            game.mob_geometry(camera, 1.0, &mut out);
        });
    });
    assert_eq!(
        *read.lock().unwrap(),
        [Some("Some(0.5)|None|0.5|-1".to_string())]
    );
}
