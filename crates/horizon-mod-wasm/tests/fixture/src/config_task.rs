//! Opt-in configuration task run by the compiled guest (`Registrar::register_configuration_task`
//! across the wasm boundary): it sends its payload to the joining client and holds configuration
//! until the client's answer finishes it, as the native `task_probe` does.
use mod_api::*;
use std::sync::Arc;

/// The native mod whose presence turns this case on (its test installs it).
pub const OBSERVER: &str = "wasm_config_task_observer";
const TASK: &str = "wasm_fixture:greet";
const HELLO: &str = "wasm_fixture:hello";
const ANSWER: &str = "wasm_fixture:answer";

struct Greet;
impl IConfigurationTask for Greet {
    fn start(&self, task: &mut dyn ConfigurationTaskContext) -> Result<(), String> {
        let hello = PayloadId(HELLO.into());
        if !task.client_has(&hello) {
            task.finish();
            return Ok(());
        }
        task.send(&hello, PayloadBytes(b"welcome".to_vec()))
            .map_err(|error| format!("{error:?}"))
    }
}

struct Answer;
impl IPayloadHandler for Answer {
    fn handle(
        &self,
        _: PayloadBytes,
        context: &mut dyn IPayloadContext,
    ) -> Result<(), PayloadHandleError> {
        assert_eq!(
            context.finish_configuration_task("wasm_fixture:other"),
            Err(PayloadContextError::NoTask)
        );
        context
            .finish_configuration_task(TASK)
            .map_err(|error| PayloadHandleError::Failed(format!("{error:?}")))
    }
}

/// The client's half: it answers the task's payload.
struct Reply;
impl IPayloadHandler for Reply {
    fn handle(
        &self,
        _: PayloadBytes,
        context: &mut dyn IPayloadContext,
    ) -> Result<(), PayloadHandleError> {
        context
            .reply(&PayloadId(ANSWER.into()), PayloadBytes(b"ok".to_vec()))
            .map(drop)
            .map_err(|error| PayloadHandleError::Failed(format!("{error:?}")))
    }
}

pub fn register(registrar: &mut dyn Registrar) {
    registrar
        .payload_handlers()
        .registrar("1")
        .executes_on(HandlerThread::Network)
        .configuration_to_client(PayloadId(HELLO.into()), Some(Arc::new(Reply)))
        .configuration_to_server(PayloadId(ANSWER.into()), Arc::new(Answer));
    registrar
        .register_configuration_task("greet", Arc::new(Greet))
        .unwrap();
}
