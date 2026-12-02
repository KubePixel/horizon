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

/// Every registered permission resolver: its mod, its node's name and kind, and the resolver.
pub fn permission_resolvers() -> &'static [(
    &'static str,
    String,
    crate::PermissionKind,
    Arc<dyn crate::PermissionResolver>,
)] {
    installed().map_or(&[], |installed| &installed.keys.permission_resolvers)
}

/// The resolver of node `name` of `kind`, if its mod registered one.
pub fn permission_resolver(
    name: &str,
    kind: crate::PermissionKind,
) -> Option<&'static Arc<dyn crate::PermissionResolver>> {
    permission_resolvers()
        .iter()
        .find(|(_, node, node_kind, _)| node == name && *node_kind == kind)
        .map(|(_, _, _, resolver)| resolver)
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
    /// Give node `name` of `kind`, which the calling mod registered before, its own answer
    /// (NeoForge's `PermissionResolver`): the built-in handler asks `resolver` in place of the
    /// node's default. A node of another mod, one not registered, or a second resolver comes back
    /// as the error and refuses the mods at startup.
    fn register_permission_resolver(
        &mut self,
        name: &str,
        kind: crate::PermissionKind,
        resolver: Arc<dyn crate::PermissionResolver>,
    ) -> Result<(), String>;
}
