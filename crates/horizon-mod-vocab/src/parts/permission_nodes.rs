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

/// Registrar operations for permission nodes.
pub trait PermissionNodesRegistrar {
    /// Register permission node `node` (NeoForge's `PermissionGatherEvent.Nodes`), owned by the
    /// calling mod, from `Hooks::register`. An invalid name, or a node of the same name and kind
    /// any mod registered already, is not registered, comes back as the error and refuses the
    /// mods at startup.
    fn register_permission_node(&mut self, node: crate::PermissionNode) -> Result<(), String>;
}
