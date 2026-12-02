//! The permission nodes mods registered (`world/permission_node.rs`).
use super::*;

/// Every registered permission node with the mod that registered it, in registration order.
pub fn permission_nodes() -> &'static [(&'static str, crate::PermissionNode)] {
    installed().map_or(&[], |installed| &installed.keys.permission_nodes)
}

/// The node of `name` and `kind`, if a mod registered it.
pub fn permission_node(
    name: &str,
    kind: crate::PermissionKind,
) -> Option<&'static crate::PermissionNode> {
    permission_nodes()
        .iter()
        .map(|(_, node)| node)
        .find(|node| node.name == name && node.kind() == kind)
}

/// Every registered permission handler, in registration order: each registering mod, the
/// handler's id and the handler.
pub fn permission_handlers() -> &'static [(&'static str, String, Arc<dyn crate::PermissionHandler>)]
{
    installed().map_or(&[], |installed| &installed.keys.permission_handlers)
}

/// The permission handler of `id`, if a mod registered it.
pub fn permission_handler(id: &str) -> Option<&'static Arc<dyn crate::PermissionHandler>> {
    permission_handlers()
        .iter()
        .find(|(_, registered, _)| registered == id)
        .map(|(_, _, handler)| handler)
}

/// Registrar operations for permission nodes.
pub trait PermissionNodesRegistrar {
    /// Register permission node `node` (NeoForge's `PermissionGatherEvent.Nodes`), owned by the
    /// calling mod, from `Hooks::register`. An invalid name, or a node of the same name and kind
    /// any mod registered already, is not registered, comes back as the error and refuses the
    /// mods at startup.
    fn register_permission_node(&mut self, node: crate::PermissionNode) -> Result<(), String>;
    /// Register permission handler `id` (`<namespace>:<path>` in a namespace the calling mod
    /// owns, or a bare path in its own) from `Hooks::register` (NeoForge's
    /// `PermissionGatherEvent.Handler`). It answers every node once a server selects it with
    /// `server.toml`'s `[permissions] handler = "<id>"`. An invalid or repeated id comes back as
    /// the error and refuses the mods at startup.
    fn register_permission_handler(
        &mut self,
        id: &str,
        handler: Arc<dyn crate::PermissionHandler>,
    ) -> Result<(), String>;
}
