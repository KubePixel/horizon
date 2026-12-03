//! `IClientPacketListenerExtension.getSessionData`: per-mod values that last one connection.
use crate::game::{execution_role::ExecutionRole, native_entity_refs::tests::with_game};
use horizon_protocol::connection::Pipe;
use mod_api::content::crash::{ModCall, ModGuard};

fn in_mod(id: &'static str) -> ModGuard {
    mod_platform::content::crash::enter_native_mod(ModCall {
        id,
        hook: "client_tick_post",
        part: None,
    })
}

#[test]
#[ignore = "daily"]
fn session_values_last_one_connection_and_belong_to_one_mod() {
    with_game(|game| {
        game.options.execution_role = ExecutionRole::Client;
        let (client, _server) = Pipe::pair();
        game.connect_local(client, "SessionA").unwrap();
        assert!(!game.client_session_set("k", vec![1]), "no calling mod");
        {
            let _a = in_mod("mod-a");
            assert!(game.client_session_set("k", vec![1, 2]));
        }
        game.ticks += 5;
        {
            let _a = in_mod("mod-a");
            assert_eq!(game.client_session_get("k"), Some(vec![1, 2]));
        }
        {
            let _b = in_mod("mod-b");
            assert_eq!(game.client_session_get("k"), None);
            assert!(!game.client_session_remove("k"));
        }
        game.client_logging_out();
        let (client, _server) = Pipe::pair();
        game.connect_local(client, "SessionB").unwrap();
        let _a = in_mod("mod-a");
        assert_eq!(game.client_session_get("k"), None);
        assert!(game.client_session_set("k", vec![3]));
        assert!(game.client_session_remove("k"));
        assert_eq!(game.client_session_get("k"), None);
    });
}
