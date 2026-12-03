//! The client's menu factory hook: a mod menu part is given the server's extra bytes as the
//! menu opens (`menu_client_open`).
use crate::game::native_entity_refs::tests::with_game;
use mod_api::{ClientHost, Hooks, MenuPart, ModEntry, Mods, Registrar, RegistrationContext};
use std::sync::{Arc, Mutex};

const MENU: &str = "factory:menu";
type Seen = Arc<Mutex<Vec<(i32, Option<[i32; 3]>, Vec<u8>)>>>;

struct Reader(Seen);
#[mod_api::horizon_part]
impl MenuPart for Reader {
    fn menu_client_open(&self, _: &dyn ClientHost, event: &mut mod_api::MenuClientOpenEvent<'_>) {
        assert_eq!(event.menu, MENU);
        self.0
            .lock()
            .unwrap()
            .push((event.window, event.pos, event.data.clone()));
    }
}
struct TestMod(Seen);
#[mod_api::__subscriptions]
impl Hooks for TestMod {
    fn register(&self, r: &mut dyn Registrar, _: &RegistrationContext) {
        r.menu_part(MENU, Reader(self.0.clone()));
    }
}

#[test]
#[ignore = "daily"]
fn a_mod_menu_part_is_given_the_servers_extra_bytes_when_the_menu_opens() {
    crate::game::in_own_process(
        "game::remote::menu_client_open_tests::a_mod_menu_part_is_given_the_servers_extra_bytes_when_the_menu_opens",
        || {
            assert!(horizon_client::containers::register_mod_menu_types([(
                MENU.to_owned(),
                1,
                0,
                Vec::new(),
                None,
                None,
            )]));
            let seen = Seen::default();
            let mods: Mods = vec![ModEntry::new("factory", Box::new(TestMod(seen.clone())))].into();
            mod_platform::testing::with_mods(mods.clone(), || {
                crate::game::api_values::install_parts(&mods).unwrap();
                with_game(|game| {
                    let extra = horizon_protocol::menu_extra::Message {
                        window: 7,
                        pos: Some([1, 64, 2]),
                        data: vec![9, 8, 7],
                    };
                    game.open_native_screen((1, 64, 2), Some((1, 64, 2)), 7, MENU, Some(extra));
                    // No extra message: the factory is told empty data.
                    game.open_native_screen((0, 0, 0), None, 8, MENU, None);
                    // A menu that is no mod menu type is not asked.
                    game.open_native_screen((0, 0, 0), None, 9, "minecraft:generic_9x3", None);
                });
            });
            assert_eq!(
                *seen.lock().unwrap(),
                [
                    (7, Some([1, 64, 2]), vec![9, 8, 7]),
                    (8, None, Vec::new())
                ]
            );
        },
    );
}
