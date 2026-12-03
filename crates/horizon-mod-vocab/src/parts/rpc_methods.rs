//! Methods a mod adds to the dedicated server's management protocol (NeoForge's
//! `RegisterRpcSchemaEvent`): each is named under the mod's namespace and has a handler the
//! server thread calls.
use super::*;
use crate::wire::{Reader, Wire, WireError, Writer};

crate::wire::wire_handlers::handler!(dyn RpcMethodHandler, "RpcMethodHandler");

/// Why a mod's management method failed; the client gets it as a JSON-RPC error.
// exhaustive: mods construct this error with a message.
#[derive(Clone, Debug, PartialEq, Eq, horizon_mod_api_macros::Wire)]
pub struct RpcError {
    /// The error's `data`.
    pub message: String,
}

impl RpcError {
    /// An error with `message`.
    pub fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
        }
    }
}

impl std::fmt::Display for RpcError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.message)
    }
}
impl std::error::Error for RpcError {}

/// A wasm handler's refused or trapped call is the method failing.
impl From<(crate::Identifier, String)> for RpcError {
    fn from((id, message): (crate::Identifier, String)) -> Self {
        Self {
            message: format!("{id}: {message}"),
        }
    }
}

/// A management method's behaviour, called on the server thread. A panic or an `Err` is a
/// JSON-RPC internal error; the server keeps running.
pub trait RpcMethodHandler: Send + Sync + 'static {
    /// The request's one parameter (`Null` when the method takes none) and the result to send.
    fn call(&self, params: &serde_json::Value) -> Result<serde_json::Value, RpcError>;

    /// [`Self::call`] with the server (NeoForge's `IMinecraftApiExtension.server()`): `host` reads
    /// and changes the running server, on the server thread. The management server calls this one;
    /// the default ignores `host` and answers [`Self::call`], so a handler that needs no server
    /// keeps working unchanged.
    fn call_with_server(
        &self,
        host: &mut dyn ServerHost,
        params: &serde_json::Value,
    ) -> Result<serde_json::Value, RpcError> {
        let _ = host;
        self.call(params)
    }
}

/// The registration side of [`RpcMethodHandler`].
pub trait RpcMethodsRegistrar {
    /// `RegisterRpcSchemaEvent`'s method: add `name` (`mymod:get_power`, in the mod's namespace) to
    /// the management protocol. `param` and `result` are a name and a schema as `rpc.discover`
    /// describes them: `boolean`, `integer`, `number`, `string`, `object`, `[schema]` for an
    /// array, or `#name` for a schema the protocol defines (`#player`). A name outside the
    /// namespace or registered twice refuses the mods. Clients call it as `mymod:get_power`; a
    /// dedicated server lists it in `rpc.discover` while the game runs.
    fn rpc_method(
        &mut self,
        name: &str,
        description: &str,
        param: Option<(&str, &str)>,
        result: Option<(&str, &str)>,
        handler: Arc<dyn RpcMethodHandler>,
    );
}

#[derive(Clone)]
pub(crate) struct RpcMethodPart {
    pub(crate) mod_index: usize,
    pub(crate) name: Box<str>,
    pub(crate) description: Box<str>,
    pub(crate) param: Option<(Box<str>, Box<str>)>,
    pub(crate) result: Option<(Box<str>, Box<str>)>,
    pub(crate) handler: Arc<dyn crate::RpcMethodHandler>,
}

/// A method an enabled mod registered, for the management server.
#[derive(Clone)]
pub struct ModRpcMethod {
    /// `mymod:get_power`.
    pub name: Box<str>,
    /// What `rpc.discover` says it does.
    pub description: Box<str>,
    /// The parameter's name and schema.
    pub param: Option<(Box<str>, Box<str>)>,
    /// The result's name and schema.
    pub result: Option<(Box<str>, Box<str>)>,
    /// What answers it.
    pub handler: Arc<dyn RpcMethodHandler>,
}

/// The management methods the enabled mods registered, in registration order.
pub fn mod_rpc_methods() -> Vec<ModRpcMethod> {
    installed().map_or_else(Vec::new, |installed| {
        installed
            .keys
            .rpc_methods
            .iter()
            .filter(|m| crate::mod_index_on(m.mod_index))
            .map(|m| ModRpcMethod {
                name: m.name.clone(),
                description: m.description.clone(),
                param: m.param.clone(),
                result: m.result.clone(),
                handler: m.handler.clone(),
            })
            .collect()
    })
}
