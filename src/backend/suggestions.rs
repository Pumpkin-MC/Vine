use pumpkin_protocol::codec::var_int::VarInt;
use pumpkin_protocol::java::client::play::{
    ArgumentType, ProtoNode, ProtoNodeType, StringProtoArgBehavior, SuggestionProviders,
};
use pumpkin_protocol::ser::{NetworkReadExt, NetworkReadSliceExt};
use pumpkin_util::version::JavaMinecraftVersion;

#[derive(Clone)]
pub(super) struct PendingSuggestion {
    pub(super) clean_cmd: String,
    pub(super) offset: usize,
    pub(super) proxy_matches: Vec<(String, Option<String>)>,
}

pub(super) fn decode_backend_suggestions(
    payload: &mut &[u8],
    version: &JavaMinecraftVersion,
) -> Result<
    (
        VarInt,
        VarInt,
        VarInt,
        Vec<pumpkin_protocol::java::client::play::CommandSuggestion>,
    ),
    (),
> {
    if *version >= JavaMinecraftVersion::V_1_13 {
        let id = payload.get_var_int().map_err(|_| ())?;
        let start = payload.get_var_int().map_err(|_| ())?;
        let length = payload.get_var_int().map_err(|_| ())?;
        let count = payload.get_var_int().map_err(|_| ())?.0;
        if !(0..=20000).contains(&count) {
            return Err(());
        }
        let mut matches = Vec::with_capacity((count as usize).min(1024));
        for _ in 0..count {
            let suggestion = payload.get_str().map_err(|_| ())?.to_string();
            let has_tooltip = payload.get_bool().map_err(|_| ())?;
            let tooltip = if has_tooltip {
                payload.get_component(version).ok()
            } else {
                None
            };
            matches.push(pumpkin_protocol::java::client::play::CommandSuggestion {
                suggestion,
                tooltip,
            });
        }
        Ok((id, start, length, matches))
    } else {
        Err(())
    }
}

pub(super) fn inject_proxy_commands(
    payload: &[u8],
    client_version: &JavaMinecraftVersion,
    permitted_commands: &[(&str, &str)],
) -> Option<Vec<u8>> {
    if *client_version < JavaMinecraftVersion::V_1_13 || permitted_commands.is_empty() {
        return None;
    }

    if payload.last() != Some(&0) {
        return None;
    }

    let mut cur = payload;
    let node_count = cur.get_var_int().ok()?.0;
    if node_count <= 0 {
        return None;
    }

    let flags = cur.get_u8().ok()?;
    if flags != 0 {
        return None;
    }

    let children_count = cur.get_var_int().ok()?.0;
    if children_count < 0 {
        return None;
    }

    let mut original_children = Vec::with_capacity(children_count as usize);
    for _ in 0..children_count {
        let child = cur.get_var_int().ok()?;
        original_children.push(child);
    }

    if cur.is_empty() {
        return None;
    }

    let nodes1_to_end = &cur[..cur.len() - 1];

    let base_index = node_count as usize;
    let mut next_node_idx = base_index;
    let mut new_root_children = Vec::new();
    let mut extra_nodes_buf = Vec::new();

    for (cmd_name, _) in permitted_commands {
        let takes_args = *cmd_name != "list";
        let is_bare_executable = !matches!(*cmd_name, "send" | "alert" | "find" | "kick");
        if takes_args {
            let lit_node = ProtoNode {
                children: vec![VarInt((next_node_idx + 1) as i32)].into_boxed_slice(),
                node_type: ProtoNodeType::Literal {
                    name: cmd_name,
                    is_executable: is_bare_executable,
                    redirect_target: None,
                    restricted: false,
                },
            };
            let arg_node = ProtoNode {
                children: Vec::new().into_boxed_slice(),
                node_type: ProtoNodeType::Argument {
                    name: "args",
                    is_executable: true,
                    redirect_target: None,
                    parser: ArgumentType::String(StringProtoArgBehavior::GreedyPhrase),
                    override_suggestion_type: Some(SuggestionProviders::AskServer),
                    restricted: false,
                },
            };

            lit_node
                .write_to(&mut extra_nodes_buf, client_version)
                .ok()?;
            arg_node
                .write_to(&mut extra_nodes_buf, client_version)
                .ok()?;

            new_root_children.push(VarInt(next_node_idx as i32));
            next_node_idx += 2;
        } else {
            let lit_node = ProtoNode {
                children: Vec::new().into_boxed_slice(),
                node_type: ProtoNodeType::Literal {
                    name: cmd_name,
                    is_executable: true,
                    redirect_target: None,
                    restricted: false,
                },
            };

            lit_node
                .write_to(&mut extra_nodes_buf, client_version)
                .ok()?;

            new_root_children.push(VarInt(next_node_idx as i32));
            next_node_idx += 1;
        }
    }

    let total_nodes = next_node_idx as i32;
    let total_root_children = original_children.len() + new_root_children.len();

    let mut new_payload = Vec::with_capacity(payload.len() + extra_nodes_buf.len() + 64);
    let _ = VarInt(total_nodes).encode(&mut new_payload);
    new_payload.push(0x00);
    let _ = VarInt(total_root_children as i32).encode(&mut new_payload);
    for child in original_children {
        let _ = child.encode(&mut new_payload);
    }
    for child in new_root_children {
        let _ = child.encode(&mut new_payload);
    }
    new_payload.extend_from_slice(nodes1_to_end);
    new_payload.extend_from_slice(&extra_nodes_buf);
    new_payload.push(0x00);

    Some(new_payload)
}

#[cfg(test)]
mod tests {
    use super::*;
    use pumpkin_protocol::ClientPacket;
    use pumpkin_protocol::java::client::play::{CCommandSuggestions, CCommands, CommandSuggestion};
    use pumpkin_util::text::TextComponent;

    #[test]
    fn test_decode_backend_suggestions() {
        let version = JavaMinecraftVersion::V_1_21_4;
        let pkt = CCommandSuggestions::new(
            VarInt(42),
            VarInt(1),
            VarInt(3),
            vec![
                CommandSuggestion {
                    suggestion: "say".to_string(),
                    tooltip: Some(TextComponent::text("broadcast message")),
                },
                CommandSuggestion {
                    suggestion: "spawnpoint".to_string(),
                    tooltip: None,
                },
            ]
            .into_boxed_slice(),
        );

        let bytes = pkt
            .serialize_packet(&version)
            .expect("serialization failed");
        let mut slice = &bytes[..];
        let _pkt_id = slice.get_var_int().expect("packet id read failed");

        let (id, start, length, matches) =
            decode_backend_suggestions(&mut slice, &version).expect("decode failed");

        assert_eq!(id.0, 42);
        assert_eq!(start.0, 1);
        assert_eq!(length.0, 3);
        assert_eq!(matches.len(), 2);
        assert_eq!(matches[0].suggestion, "say");
        assert!(matches[0].tooltip.is_some());
        assert_eq!(matches[1].suggestion, "spawnpoint");
        assert!(matches[1].tooltip.is_none());
    }

    #[test]
    fn test_merge_pending_proxy_and_backend_suggestions() {
        let version = JavaMinecraftVersion::V_1_21_4;
        let mut backend_matches = vec![
            CommandSuggestion {
                suggestion: "server".to_string(), // duplicate name with proxy
                tooltip: None,
            },
            CommandSuggestion {
                suggestion: "status".to_string(),
                tooltip: None,
            },
        ];

        let pending_proxy_matches = vec![
            (
                "server".to_string(),
                Some("Switch or view backend server".to_string()),
            ),
            (
                "send".to_string(),
                Some("Send players to a backend".to_string()),
            ),
        ];

        // Deduplicate and merge proxy matches into backend matches
        for (cmd_name, tooltip) in pending_proxy_matches {
            if !backend_matches
                .iter()
                .any(|bm| bm.suggestion.eq_ignore_ascii_case(&cmd_name))
            {
                backend_matches.push(CommandSuggestion {
                    suggestion: cmd_name,
                    tooltip: tooltip.map(TextComponent::text),
                });
            }
        }
        backend_matches.sort_by(|a, b| a.suggestion.cmp(&b.suggestion));

        assert_eq!(backend_matches.len(), 3);
        assert_eq!(backend_matches[0].suggestion, "send");
        assert_eq!(backend_matches[1].suggestion, "server");
        assert_eq!(backend_matches[2].suggestion, "status");

        let merged = CCommandSuggestions::new(
            VarInt(10),
            VarInt(1),
            VarInt(1),
            backend_matches.into_boxed_slice(),
        );
        let serialized = merged.serialize_packet(&version);
        assert!(serialized.is_ok());
    }

    #[test]
    fn test_inject_proxy_commands() {
        let version = JavaMinecraftVersion::V_1_21_4;
        let root_node = ProtoNode {
            children: vec![VarInt(1)].into_boxed_slice(),
            node_type: ProtoNodeType::Root,
        };
        let say_node = ProtoNode {
            children: Vec::new().into_boxed_slice(),
            node_type: ProtoNodeType::Literal {
                name: "say",
                is_executable: true,
                redirect_target: None,
                restricted: false,
            },
        };
        let pkt = CCommands::new(vec![root_node, say_node].into_boxed_slice(), VarInt(0));
        let bytes = pkt.serialize_packet(&version).expect("serialize commands");
        let mut slice = &bytes[..];
        let _pkt_id = slice.get_var_int().expect("read pkt id");

        let permitted = [("server", "desc"), ("list", "desc")];
        let injected = inject_proxy_commands(slice, &version, &permitted)
            .expect("inject_proxy_commands failed");

        let mut cur = &injected[..];
        let total_nodes = cur.get_var_int().unwrap();
        // Original: 2 (root, say). Added: server (literal + args: 2), list (literal: 1). Total: 5.
        assert_eq!(total_nodes.0, 5);

        let root_flags = cur.get_u8().unwrap();
        assert_eq!(root_flags, 0); // Root node flag

        let root_children_count = cur.get_var_int().unwrap();
        // Original 1 (say) + 2 new root commands (server, list) = 3
        assert_eq!(root_children_count.0, 3);

        let c1 = cur.get_var_int().unwrap();
        assert_eq!(c1.0, 1); // say
        let c2 = cur.get_var_int().unwrap();
        assert_eq!(c2.0, 2); // server
        let c3 = cur.get_var_int().unwrap();
        assert_eq!(c3.0, 4); // list (index 2 is server literal, 3 is server args, 4 is list literal)

        // The packet must end with VarInt(0) for root_node_index
        assert_eq!(injected.last(), Some(&0));
    }
}
