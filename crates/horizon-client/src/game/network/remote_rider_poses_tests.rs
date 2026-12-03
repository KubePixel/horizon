#![cfg(test)]
//! `horizon:rider_poses`: a Horizon server's word on which riders are drawn standing.
use crate::game::{
    Audio, Game, Options, Progress, Settings, execution_role::ExecutionRole, load_resources,
};
use horizon_protocol::packets::{
    configuration::CustomPayload,
    play::{self, Clientbound as C},
};

/// A client that is told its zombie rider stands draws it standing, with no part of its own, and
/// sits it again when the set no longer names it.
#[test]
#[ignore = "daily"]
fn a_servers_rider_poses_stand_a_remote_rider() {
    let root = std::path::PathBuf::from(std::env::var_os("HORIZON_TEST_RESOURCES").unwrap());
    let settings = Settings::default();
    let loaded = load_resources(
        horizon_assets::resource_source::ResourceRoot::directory(root.clone()),
        Vec::new(),
        None,
        &root,
        &settings,
        std::time::Instant::now(),
        false,
        ExecutionRole::IntegratedServer,
        &Progress::new(),
        &mut |_, _| unreachable!(),
    )
    .unwrap();
    let mut options = Options::parse(std::iter::empty()).unwrap().unwrap();
    options.resources = root.clone();
    options.execution_role = ExecutionRole::Client;
    let mut game = Game::new(
        &loaded.resources,
        loaded.pack,
        loaded.gui.unwrap(),
        options,
        settings,
        Audio::silent(&horizon_assets::resource_source::ResourceSource::directory(
            root.clone(),
        )),
        None,
    )
    .unwrap();
    let (client, _server) = horizon_protocol::connection::Pipe::pair();
    game.connect_local(client, "RiderPosesTest").unwrap();
    for (id, name) in [(41, "minecart"), (43, "zombie")] {
        let kind = game
            .remote
            .as_ref()
            .unwrap()
            .builtin
            .get("minecraft:entity_type")
            .unwrap()
            .id(&format!("minecraft:{name}"))
            .unwrap();
        game.handle_packet(C::AddEntity(play::AddEntity {
            id,
            uuid: id as u128,
            kind,
            position: [0.0, 64.0, 0.0],
            velocity: [0.0; 3],
            pitch: 0,
            yaw: 0,
            head_yaw: 0,
            data: 0,
        }))
        .unwrap();
    }
    game.remote_set_passengers(41, &[43]);
    assert!(
        game.mobs[0].extra.sits(),
        "vanilla draws every passenger sitting"
    );
    let told = |ids: &[i32]| {
        C::CustomPayload(CustomPayload {
            channel: horizon_protocol::rider_poses::CHANNEL.into(),
            data: horizon_protocol::rider_poses::encode(ids),
        })
    };
    game.handle_packet(told(&[43])).unwrap();
    assert!(!game.mobs[0].extra.sits(), "the server stood it up");
    game.handle_packet(told(&[])).unwrap();
    assert!(game.mobs[0].extra.sits());
}
