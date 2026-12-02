//! Exports of the permission node types and the installed node table.
pub use world::permission_node::{
    PermissionDefault, PermissionError, PermissionKind, PermissionNode, PermissionValue,
};
mod __private {
    pub use crate::parts::{permission_node, permission_nodes};
}
