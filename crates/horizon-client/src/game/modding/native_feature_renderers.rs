//! Feature renderers (`native_register_feature_renderers`, NeoForge's
//! `RegisterFeatureRenderersEvent`): mods register feature types, anything on the client submits
//! features of them (`Game::submit_feature`), and each frame the renderer of a type is asked once
//! with that type's features after its stage's geometry.
use super::Game;
use mod_api::{FeatureError, FeatureRenderer, RenderFeature, RenderLevelStage};
use std::sync::{
    Mutex, PoisonError,
    atomic::{AtomicBool, Ordering},
};

/// The registered renderers, sorted by (stage position, order); first registration of a type wins.
static RENDERERS: Mutex<Vec<FeatureRenderer>> = Mutex::new(Vec::new());
/// The frame's submitted features, by type, in submission order.
static QUEUE: Mutex<Vec<(String, RenderFeature)>> = Mutex::new(Vec::new());
/// Whether any renderer exists: the one load a frame costs when no mod registers one.
static ANY: AtomicBool = AtomicBool::new(false);

fn lock<T>(m: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    m.lock().unwrap_or_else(PoisonError::into_inner)
}

/// `namespace:path` outside vanilla's namespace.
fn valid_type(id: &str) -> bool {
    let ok = |s: &str, extra: &str| {
        !s.is_empty()
            && s.chars().all(|c| {
                c.is_ascii_lowercase()
                    || c.is_ascii_digit()
                    || "_-.".contains(c)
                    || extra.contains(c)
            })
    };
    id.split_once(':')
        .is_some_and(|(ns, path)| ns != "minecraft" && ok(ns, "") && ok(path, "/"))
}

fn stage_index(stage: RenderLevelStage) -> usize {
    RenderLevelStage::ALL
        .iter()
        .position(|s| *s == stage)
        .unwrap_or(usize::MAX)
}

/// Keep the mods' renderers, replacing the earlier ones; invalid or repeated types are dropped.
pub(super) fn register(renderers: Vec<FeatureRenderer>) {
    let mut kept: Vec<FeatureRenderer> = Vec::new();
    for r in renderers {
        if !valid_type(&r.feature_type) {
            log::warn!(
                "Horizon: feature renderer {:?}: not a mod namespaced id, skipped",
                r.feature_type
            );
        } else if kept.iter().any(|k| k.feature_type == r.feature_type) {
            log::warn!(
                "Horizon: feature renderer {}: already registered, skipped",
                r.feature_type
            );
        } else {
            kept.push(r);
        }
    }
    kept.sort_by_key(|r| (stage_index(r.stage), r.order));
    ANY.store(!kept.is_empty(), Ordering::Relaxed);
    *lock(&RENDERERS) = kept;
}

impl Game<'_> {
    /// Queue `feature` for the renderer of `feature_type`, drawn this frame.
    pub(super) fn submit_feature(
        &self,
        feature_type: &str,
        feature: &RenderFeature,
    ) -> Result<(), FeatureError> {
        if !ANY.load(Ordering::Relaxed)
            || !lock(&RENDERERS)
                .iter()
                .any(|r| r.feature_type == feature_type)
        {
            return Err(FeatureError::UnknownType);
        }
        if feature.data.len() > RenderFeature::MAX_DATA {
            return Err(FeatureError::TooLarge);
        }
        if !feature.origin.iter().all(|v| v.is_finite())
            || !feature.transform.iter().all(|v| v.is_finite())
        {
            return Err(FeatureError::NonFinite);
        }
        let mut queue = lock(&QUEUE);
        if queue.len() >= RenderFeature::MAX_PER_FRAME {
            return Err(FeatureError::TooMany);
        }
        queue.push((feature_type.to_owned(), feature.clone()));
        Ok(())
    }

    /// Ask each renderer of `stage`, in order, once with its type's queued features.
    pub(super) fn draw_features(
        &self,
        stage: RenderLevelStage,
        view: &mod_api::WorldRenderView,
        draw: &mut horizon_client::world_geometry::WorldGeometry,
    ) {
        if !ANY.load(Ordering::Relaxed) {
            return;
        }
        let types: Vec<String> = lock(&RENDERERS)
            .iter()
            .filter(|r| r.stage == stage)
            .map(|r| r.feature_type.clone())
            .collect();
        for feature_type in types {
            // Taken out of the lock: the renderer may submit again.
            let features: Vec<RenderFeature> = {
                let mut queue = lock(&QUEUE);
                let (mine, rest): (Vec<_>, Vec<_>) = std::mem::take(&mut *queue)
                    .into_iter()
                    .partition(|(t, _)| *t == feature_type);
                *queue = rest;
                mine.into_iter().map(|(_, f)| f).collect()
            };
            if !features.is_empty() {
                self.native_render_features(&feature_type, &features, view, draw);
            }
        }
    }

    /// Drop what no renderer drew this frame.
    pub(super) fn clear_features(&self) {
        if ANY.load(Ordering::Relaxed) {
            lock(&QUEUE).clear();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::native_entity_refs::tests::with_client_game;
    use glam::Mat4;
    use horizon_client::world_geometry::WorldGeometry;
    use mod_api::__private::game::RegistrationContextNew as _;
    use mod_api::{
        ClientHost, Hooks, ModEntry, RegisterFeatureRenderersEvent, RenderFeaturesEvent,
        RenderLevelStageEvent, WorldDepth, WorldLine,
    };

    const KIND: &str = "mod_a:cap";
    static ASKED: Mutex<Vec<(String, usize)>> = Mutex::new(Vec::new());
    static ERRORS: Mutex<Vec<Result<(), FeatureError>>> = Mutex::new(Vec::new());

    struct A;
    #[mod_api::__subscriptions]
    impl Hooks for A {
        fn register_feature_renderers(
            &self,
            _: &mod_api::RegistrationContext,
            event: &mut RegisterFeatureRenderersEvent<'_>,
        ) {
            event
                .renderers
                .push(FeatureRenderer::new(KIND, RenderLevelStage::AfterLevel, 0));
        }
        fn render_features(&self, _: &dyn ClientHost, event: &mut RenderFeaturesEvent<'_>) {
            if event.feature_type != KIND {
                return;
            }
            ASKED
                .lock()
                .unwrap()
                .push((event.feature_type.to_owned(), event.features.len()));
            for f in event.features {
                let o = f.origin;
                let line = WorldLine::new(
                    o,
                    [o[0] + 1.0, o[1], o[2]],
                    0xFFFFFFFF,
                    1.0,
                    WorldDepth::Tested,
                );
                event.draw.lines(&[line]).unwrap();
            }
        }
    }

    /// Mod B's layer: submits the feature twice, and once a type nobody registered.
    struct B;
    #[mod_api::__subscriptions]
    impl Hooks for B {
        fn render_level_stage(&self, host: &dyn ClientHost, event: &mut RenderLevelStageEvent<'_>) {
            if event.stage != RenderLevelStage::AfterSky {
                return;
            }
            let mut errors = ERRORS.lock().unwrap();
            for x in [2.0, 4.0] {
                let f = RenderFeature::new([x, 64.0, -2.0], vec![1, 2, 3]);
                errors.push(host.submit_feature(KIND, &f));
            }
            let f = RenderFeature::new([0.0; 3], vec![]);
            errors.push(host.submit_feature("mod_b:nothing", &f));
        }
    }

    fn frame(game: &mut crate::game::Game<'_>) -> usize {
        let mut draw = WorldGeometry::default();
        game.fill_world_geometry(false, [0.0; 3], Mat4::IDENTITY, 0.0, &mut draw, &mut vec![]);
        draw.batch().lines.len()
    }

    #[test]
    #[ignore = "daily"]
    fn a_feature_type_is_drawn_once_with_every_feature_submitted_for_it() {
        crate::game::in_own_process(
            "game::native_feature_renderers::tests::a_feature_type_is_drawn_once_with_every_feature_submitted_for_it",
            || {
                with_client_game(|game| {
                    mod_platform::__private::install(
                        vec![
                            ModEntry::new("mod_a", Box::new(A)),
                            ModEntry::new("mod_b", Box::new(B)),
                        ]
                        .into(),
                    );
                    // Nothing registered: a frame asks no one and a submission is refused.
                    assert_eq!(frame(game), 0);
                    assert_eq!(
                        game.submit_feature(KIND, &RenderFeature::new([0.0; 3], vec![])),
                        Err(FeatureError::UnknownType)
                    );
                    ERRORS.lock().unwrap().clear();

                    let mut renderers = Vec::new();
                    Game::native_register_feature_renderers(
                        &mod_api::RegistrationContext::new(),
                        &mut renderers,
                    );
                    // An invalid type is dropped, a repeat is dropped.
                    renderers.push(FeatureRenderer::new(
                        "minecraft:x",
                        RenderLevelStage::AfterSky,
                        0,
                    ));
                    renderers.push(FeatureRenderer::new(KIND, RenderLevelStage::AfterSky, 0));
                    register(renderers);
                    assert_eq!(lock(&RENDERERS).len(), 1);

                    let n = frame(game);
                    assert_eq!(
                        n,
                        2,
                        "both features geometry appears {:?} {:?}",
                        ASKED.lock().unwrap(),
                        ERRORS.lock().unwrap()
                    );
                    assert_eq!(*ASKED.lock().unwrap(), vec![(KIND.to_owned(), 2)]);
                    assert_eq!(
                        *ERRORS.lock().unwrap(),
                        vec![Ok(()), Ok(()), Err(FeatureError::UnknownType)]
                    );
                    // Nothing outlives the frame.
                    ASKED.lock().unwrap().clear();
                    ERRORS.lock().unwrap().clear();
                    assert_eq!(frame(game), 2);
                    assert_eq!(*ASKED.lock().unwrap(), vec![(KIND.to_owned(), 2)]);
                });
            },
        );
    }
}
