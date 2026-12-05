use super::{Game, Screen, client_screen_tests::logged_in};
use crate::game::{
    books::BookScreen,
    event_loop::EventLoopCtl,
    input_trace::InputOrigin,
    native_entity_refs::tests::{run_fresh_cases, with_client_game},
};
use horizon_client::text::Text;
use mod_api::{ClientHost, Flow, Hooks, ModEntry, ScreenPreeditPostEvent, ScreenPreeditPreEvent};
use std::sync::{Arc, Mutex};
use winit::{
    dpi::PhysicalSize,
    event::{Ime, WindowEvent},
    event_loop::{ControlFlow, EventLoop},
    window::Window,
};

const SIZE: [u32; 2] = [640, 480];

#[derive(Default)]
struct Trace {
    /// Whether `screen_preedit_pre` cancels the composition.
    cancel: bool,
    /// Each `screen_preedit_post`: the composed text and the caret's byte offset.
    posts: Vec<(String, usize)>,
}

struct Probe(Arc<Mutex<Trace>>);

#[mod_api::__subscriptions]
impl Hooks for Probe {
    fn screen_preedit_pre(&self, _: &dyn ClientHost, _: &mut ScreenPreeditPreEvent<'_>) -> Flow {
        if self.0.lock().unwrap().cancel {
            Flow::Cancel
        } else {
            Flow::Continue
        }
    }

    fn screen_preedit_post(&self, _: &dyn ClientHost, event: &mut ScreenPreeditPostEvent<'_>) {
        self.0
            .lock()
            .unwrap()
            .posts
            .push((event.full_text.to_owned(), event.caret_position));
    }
}

struct TestLoop;
impl EventLoopCtl for TestLoop {
    fn exit(&self) {
        panic!("composition input must not close the window");
    }

    fn set_control_flow(&self, _: ControlFlow) {}
}

fn send_event(game: &mut Game<'_>, event: WindowEvent) {
    let id = game.window.as_ref().unwrap().id();
    game.handle_window_event(&TestLoop, id, event, InputOrigin::Agent);
    assert!(game.error.is_none());
}

/// An open book has no text field: no field takes the composition, so the post hook gets it.
#[test]
#[ignore = "daily"]
fn a_composition_no_text_field_takes_reaches_the_post_hook_unless_pre_cancels() {
    if run_fresh_cases(
        "game::native_client_screens::book_preedit_post_tests::a_composition_no_text_field_takes_reaches_the_post_hook_unless_pre_cancels",
        "HORIZON_BOOK_PREEDIT_POST_FIXTURE",
        &["1"],
    ) {
        return;
    }
    let trace = Arc::new(Mutex::new(Trace::default()));
    let mods = vec![ModEntry::new(
        "preedit-post",
        Box::new(Probe(trace.clone())),
    )]
    .into();
    mod_platform::testing::with_mods(mods, || {
        with_client_game(|game| {
            let mut builder = EventLoop::builder();
            #[cfg(target_os = "linux")]
            {
                use winit::platform::x11::EventLoopBuilderExtX11;
                builder.with_x11().with_any_thread(true);
            }
            #[cfg(target_os = "windows")]
            {
                use winit::platform::windows::EventLoopBuilderExtWindows;
                builder.with_any_thread(true);
            }
            let event_loop = builder.build().unwrap();
            #[allow(deprecated)]
            let window = Arc::new(
                event_loop
                    .create_window(
                        Window::default_attributes()
                            .with_visible(false)
                            .with_inner_size(PhysicalSize::new(SIZE[0], SIZE[1])),
                    )
                    .unwrap(),
            );
            game.options.offscreen = true;
            game.renderer = Some(game.new_renderer(window.clone()).unwrap());
            game.window = Some(window);
            let _reader = logged_in(game);
            game.remote.as_mut().unwrap().level_load.finish();
            game.title = None;
            game.screen = Screen::Playing;
            game.open_book(BookScreen::View {
                pages: ["first"].map(Text::literal).into(),
                page: 0,
                lectern: None,
            });

            send_event(
                game,
                WindowEvent::Ime(Ime::Preedit("語".into(), Some((3, 3)))),
            );
            let posts = std::mem::take(&mut trace.lock().unwrap().posts);
            assert_eq!(posts.len(), 1, "the post hook gets the composition once");
            assert_eq!(posts[0].0, "語");
            assert_eq!(posts[0].1, 3, "the caret at the end of the text (byte 3)");

            // A cancelled pre ends the composition before the post hook.
            trace.lock().unwrap().cancel = true;
            send_event(
                game,
                WindowEvent::Ime(Ime::Preedit("語".into(), Some((3, 3)))),
            );
            assert!(
                trace.lock().unwrap().posts.is_empty(),
                "a composition the pre hook cancelled reaches no post hook"
            );
        });
    });
}
