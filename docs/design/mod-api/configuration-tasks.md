# Design: mod configuration tasks

**Slice 1 is built (native):** `Registrar::register_configuration_task`, the tasks captured with the server's payload table (`raw_payloads::Local::configuration_tasks`, so the connection threads read them) and run after the built-in tasks (`lan/conn.rs`, `run_configuration_tasks`), `ConfigurationTaskContext` (`send`, `client_has`, `finish`, `disconnect`) and `IPayloadContext::finish_configuration_task`; tested end to end in `payload_transport/config_tests.rs`. A main-thread handler's finish is noticed at the next packet the client sends (its keep-alive answer at the latest). Slices 2 (wasm parity tests) and 3 (port tool, done with slice 1) remain as listed.

Proposed contract for NeoForge's `RegisterConfigurationTasksEvent` (`ICustomConfigurationTask`),
which 6 of the 323 measured ATM10 jars use (`horizon-port-pack events`; among them Mekanism,
CodeChickenLib and a config library): a mod sends a joining client something during the
configuration phase, typically its server config, and holds the client there until the
client answers. No NeoForge source was read; the counterpart is from its public event names.

## What exists

- **Configuration payloads.** `PayloadRegistrar::configuration_to_client`,
  `configuration_to_server` and `configuration_bidirectional` register payloads of the
  configuration protocol; their handlers run with `PayloadProtocol::Configuration`, no player
  (`PayloadContextError::NoPlayer`), and on the connection's thread no game host
  (`WrongThread`) unless the handler asks for the main thread.
- **Built-in tasks.** The connection thread (`lan/conn.rs`, the configuration sequence) runs the
  code of conduct task, then the resource pack offer, each sending a packet and reading
  packets through `wait_alive` (which keeps the connection alive) until its answer, then sends
  `FinishConfiguration`. A finish from the client during a task drops it ("Unexpected
  configuration task"), as vanilla's `finishCurrentTask` of the wrong type does.

## Contract

```rust
struct SyncConfig;
impl IConfigurationTask for SyncConfig {
    fn start(&self, task: &mut dyn ConfigurationTaskContext) -> Result<(), ConfigurationTaskError> {
        task.send(&PayloadId("mymod:config".into()), my_config_bytes())
    }
}
// register: r.register_configuration_task("mymod:sync_config", Arc::new(SyncConfig));
// the client's answer, a configuration_to_server payload's handler:
//     context.finish_configuration_task("mymod:sync_config")
```

| Point | Rule |
| --- | --- |
| Registration | `Registrar::register_configuration_task(id, task)` from `Hooks::register`; `id` in a namespace the mod owns, registered once. |
| Order | After the built-in tasks, in registration order (dependency order between mods), one at a time, before `FinishConfiguration`: vanilla's task queue. |
| Start | `start` runs on the connection's thread with a `ConfigurationTaskContext`: `send(id, bytes)` (a registered configuration payload the client has), `client_has(id)`, `disconnect(reason)` and `finish()`. No game host: a task sends what its mod already holds (its config). |
| Skipping | A task whose payloads the client doesn't have (a vanilla client, a client without the mod) is skipped by its own `start`, which calls `finish()` at once after `client_has` says no. |
| Finish | The task ends when `finish()` is called, from `start` or from a configuration payload handler's `IPayloadContext::finish_configuration_task(id)`. Finishing a task that isn't the running one is an error that drops the connection, as vanilla's wrong-type finish. |
| Waiting | While a task runs the connection reads configuration packets as the built-in tasks do (keep-alives, client information, payloads to their handlers). A client finishing the configuration first is dropped. |
| Failure | An error from `start`, a panic or a trap drops that connection with a logged reason; other connections and the server go on. |
| Cost | No registered task: nothing changes in the sequence. |

## On wasm

`IConfigurationTask` is a trait object like `IPayloadHandler`, called on the connection's thread.
A wasm mod's task is reached the way its payload handlers are; the context methods are imports.
Nothing of the mod's types crosses: `send` takes bytes.

## Slices

1. Registration, the sequence step after the built-in tasks, `start` with `send`, `client_has`,
   `finish` and `disconnect`, `finish_configuration_task` on the payload context; native tests on
   the configuration peer (`payload_transport/config_tests.rs`).
2. Wasm parity, the same tests on a wasm mod.
3. The port tool maps `RegisterConfigurationTasksEvent`.
