//! Validation for the permission nodes mods register.
use super::*;

impl PermissionNodesRegistrar for PartRegistrar {
    fn register_permission_node(&mut self, node: crate::PermissionNode) -> Result<(), String> {
        let reason = if !crate::PermissionNode::valid_name(&node.name) {
            Some("invalid name")
        } else if matches!(node.default, crate::PermissionDefault::Level(level) if level > 4) {
            Some("permission level above 4")
        } else if node.contexts.iter().enumerate().any(|(i, key)| {
            node.contexts[..i]
                .iter()
                .any(|prior| prior.name == key.name)
        }) {
            Some("a context key declared twice")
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

    fn register_permission_resolver(
        &mut self,
        name: &str,
        kind: crate::PermissionKind,
        resolver: Arc<dyn crate::PermissionResolver>,
    ) -> Result<(), String> {
        let owned =
            self.parts.permission_nodes.iter().any(|(owner, node)| {
                *owner == self.mod_id && node.name == name && node.kind() == kind
            });
        let reason = if !owned {
            Some("not a node this mod registered")
        } else if self
            .parts
            .permission_resolvers
            .iter()
            .any(|(_, node, node_kind, _)| node == name && *node_kind == kind)
        {
            Some("given a resolver twice")
        } else {
            None
        };
        if let Some(reason) = reason {
            let message = format!(
                "mod {}: permission resolver for {name:?} ({kind:?}): {reason}",
                self.mod_id
            );
            self.refused.push(message.clone());
            return Err(message);
        }
        self.parts
            .permission_resolvers
            .push((self.mod_id, name.to_owned(), kind, resolver));
        Ok(())
    }

    fn register_permission_handler(
        &mut self,
        id: &str,
        handler: Arc<dyn crate::PermissionHandler>,
    ) -> Result<(), String> {
        let result = owned_declaration_id(self.mod_id, id).and_then(|id| {
            if self
                .parts
                .permission_handlers
                .iter()
                .any(|(_, prior, _)| *prior == id)
            {
                Err(format!("permission handler {id} is registered twice"))
            } else {
                Ok(id)
            }
        });
        match result {
            Ok(id) => {
                self.parts
                    .permission_handlers
                    .push((self.mod_id, id, handler));
                Ok(())
            }
            Err(reason) => {
                let message = format!("mod {} permission handler {id:?}: {reason}", self.mod_id);
                self.refused.push(message.clone());
                Err(message)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Allow;
    impl crate::PermissionHandler for Allow {
        fn permission(
            &self,
            _: &crate::PermissionNode,
            _: u128,
            _: Option<crate::PlayerRef>,
            default: crate::PermissionValue,
            _: &[crate::PermissionContext],
        ) -> Result<crate::PermissionValue, crate::PermissionError> {
            Ok(default)
        }
    }

    #[test]
    fn handlers_are_owned_qualified_and_registered_once() {
        let mut registrar = PartRegistrar::new("garden");
        registrar
            .register_permission_handler("policy", Arc::new(Allow))
            .unwrap();
        assert!(
            registrar
                .register_permission_handler("garden:policy", Arc::new(Allow))
                .is_err(),
            "twice"
        );
        assert!(
            registrar
                .register_permission_handler("other:policy", Arc::new(Allow))
                .is_err(),
            "another mod's namespace"
        );
        assert_eq!(registrar.refused.len(), 2);
        let ids: Vec<_> = registrar
            .parts
            .permission_handlers
            .iter()
            .map(|(owner, id, _)| (*owner, id.as_str()))
            .collect();
        assert_eq!(ids, [("garden", "garden:policy")]);
    }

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
