//! Validation for the permission nodes mods register.
use super::*;

impl PermissionNodesRegistrar for PartRegistrar {
    fn register_permission_node(&mut self, node: crate::PermissionNode) -> Result<(), String> {
        let reason = if !crate::PermissionNode::valid_name(&node.name) {
            Some("invalid name")
        } else if matches!(node.default, crate::PermissionDefault::Level(level) if level > 4) {
            Some("permission level above 4")
        } else if self
            .parts
            .permission_nodes
            .iter()
            .any(|(_, prior)| prior.name == node.name && prior.kind() == node.kind())
        {
            Some("registered twice")
        } else {
            None
        };
        if let Some(reason) = reason {
            let message = format!(
                "mod {}: permission node {:?} ({:?}): {reason}",
                self.mod_id,
                node.name,
                node.kind()
            );
            self.refused.push(message.clone());
            return Err(message);
        }
        self.parts.permission_nodes.push((self.mod_id, node));
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nodes_are_typed_owned_and_refused_twice_or_malformed() {
        let mut registrar = PartRegistrar::new("first");
        let home = crate::PermissionNode::level("first.command.home", 2);
        registrar.register_permission_node(home.clone()).unwrap();
        // The same name with another kind is another node.
        let limit =
            crate::PermissionNode::value("first.command.home", crate::PermissionValue::Int(3));
        registrar.register_permission_node(limit).unwrap();
        registrar.mod_id = "second";
        assert!(
            registrar.register_permission_node(home).is_err(),
            "twice, by any mod"
        );
        for bad in ["", "a..b", ".a", "a b", "a*"] {
            assert!(
                registrar
                    .register_permission_node(crate::PermissionNode::level(bad, 0))
                    .is_err(),
                "{bad}"
            );
        }
        assert!(
            registrar
                .register_permission_node(crate::PermissionNode::level("x.y", 5))
                .is_err()
        );
        assert_eq!(registrar.refused.len(), 7);
        let owners: Vec<_> = registrar
            .parts
            .permission_nodes
            .iter()
            .map(|(owner, node)| (*owner, node.kind()))
            .collect();
        assert_eq!(
            owners,
            [
                ("first", crate::PermissionKind::Bool),
                ("first", crate::PermissionKind::Int)
            ]
        );
    }
}
