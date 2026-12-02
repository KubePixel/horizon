use super::*;

impl Hub {
    /// Publish the frozen server token inventory before sending any command trees.
    pub fn set_selector_tokens(
        &mut self,
        tokens: Vec<horizon_client_core::registries::SelectorToken>,
    ) {
        self.selector_tokens = tokens;
    }

    /// Commands.sendCommands: the command tree for this player. Public because `Hub::set_mod_commands`, a function
    /// replacement's target (`tools/ci/fn-replace-check/lower`), calls it from a copy in another crate.
    pub fn send_commands(&self, i: usize) {
        let g = &self.guests[i];
        let mut packet = self.commands_packet(g.permission);
        // What the mods took out is not in the tree the client gets.
        if !g.hidden_commands.is_empty() {
            let hidden: Vec<i32> = packet
                .nodes
                .iter()
                .enumerate()
                .filter(|(_, n)| n.kind == 1 && g.hidden_commands.contains(&n.name))
                .map(|(i, _)| i as i32)
                .collect();
            let root = packet.root as usize;
            if let Some(root) = packet.nodes.get_mut(root) {
                root.children.retain(|c| !hidden.contains(c));
            }
        }
        for path in &g.refused_command_paths {
            refuse_path(&mut packet, path);
        }
        if g.brand == "horizon" {
            g.send(&C::CustomPayload(
                horizon_protocol::packets::configuration::CustomPayload {
                    channel: crate::lan::commands::selector_sync::CHANNEL.into(),
                    data: crate::lan::commands::selector_sync::encode(&self.selector_tokens),
                },
            ));
        }
        g.send(&C::Commands(packet));
    }
}

/// Takes the node at `path` (names from the root) out of `packet`'s tree for a player its
/// permission node refuses: a leaf goes, a node with children stays to reach them but no longer
/// runs. A path the tree doesn't have changes nothing.
pub(crate) fn refuse_path(packet: &mut play::Commands, path: &[String]) {
    let mut parent = packet.root as usize;
    let mut at = None;
    for name in path {
        let Some(node) = packet.nodes.get(parent) else {
            return;
        };
        let Some(child) = node.children.iter().copied().find(|&c| {
            packet
                .nodes
                .get(c as usize)
                .is_some_and(|n| n.name == *name)
        }) else {
            return;
        };
        at = Some((parent, child));
        parent = child as usize;
    }
    let Some((parent, child)) = at else {
        return;
    };
    if packet.nodes[child as usize].children.is_empty() {
        packet.nodes[parent].children.retain(|&c| c != child);
    } else {
        packet.nodes[child as usize].executable = false;
    }
}

#[cfg(test)]
mod refuse_tests {
    use super::*;

    fn node(name: &str, kind: u8, executable: bool, children: Vec<i32>) -> play::CommandNode {
        play::CommandNode {
            kind,
            executable,
            restricted: false,
            children,
            redirect: None,
            name: name.into(),
            parser: None,
            suggestions: None,
        }
    }

    #[test]
    fn a_refused_leaf_goes_and_a_refused_branch_stops_running() {
        // root -> home (runnable) -> list (runnable); root -> warp (runnable)
        let mut packet = play::Commands {
            nodes: vec![
                node("", 0, false, vec![1, 3]),
                node("home", 1, true, vec![2]),
                node("list", 1, true, vec![]),
                node("warp", 1, true, vec![]),
            ],
            root: 0,
        };
        refuse_path(&mut packet, &["warp".into()]);
        assert_eq!(packet.nodes[0].children, [1]);
        refuse_path(&mut packet, &["home".into()]);
        assert!(!packet.nodes[1].executable && packet.nodes[2].executable);
        assert_eq!(packet.nodes[1].children, [2]);
        refuse_path(&mut packet, &["home".into(), "list".into()]);
        assert!(packet.nodes[1].children.is_empty());
        refuse_path(&mut packet, &["nothing".into()]);
        assert_eq!(packet.nodes[0].children, [1]);
    }
}
