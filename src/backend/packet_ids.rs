use bytes::Bytes;
use pumpkin_protocol::ClientPacket;
use pumpkin_protocol::codec::var_int::VarInt;
use pumpkin_protocol::ser::{NetworkWriteExt, WritingError};
use pumpkin_util::version::JavaMinecraftVersion;

use crate::protocol::{PacketKind, ProtocolVersion};

#[derive(Clone, Copy)]
pub struct PacketIds {
    kind: PacketKind,
    since: u32,
}

impl PacketIds {
    const fn new(kind: PacketKind) -> Self {
        Self { kind, since: 0 }
    }

    const fn since(kind: PacketKind, protocol: u32) -> Self {
        Self {
            kind,
            since: protocol,
        }
    }

    pub fn get(self, version: JavaMinecraftVersion) -> Option<i32> {
        let protocol = u32::try_from(version.protocol_version()).ok()?;
        if protocol < self.since {
            return None;
        }
        self.kind.id(ProtocolVersion(protocol))
    }

    pub fn serialize(
        self,
        packet: &impl ClientPacket,
        version: &JavaMinecraftVersion,
    ) -> Result<Bytes, WritingError> {
        let id = self
            .get(*version)
            .ok_or(WritingError::UnsupportedVersion(*version))?;
        let mut buf = Vec::new();
        buf.write_var_int(&VarInt(id))?;
        packet.write_packet_data(&mut buf, version)?;
        Ok(buf.into())
    }
}

pub const CONFIG_CLIENT_INFORMATION: PacketIds =
    PacketIds::new(PacketKind::ConfigClientInformation);
pub const CONFIG_CUSTOM_PAYLOAD: PacketIds =
    PacketIds::new(PacketKind::ConfigServerboundPluginMessage);
pub const CONFIG_FINISH_ACK: PacketIds = PacketIds::new(PacketKind::ConfigFinishAck);
pub const CONFIG_DISCONNECT: PacketIds = PacketIds::new(PacketKind::ConfigDisconnect);

pub const CONFIGURATION_ACK: PacketIds = PacketIds::new(PacketKind::ConfigurationAcknowledged);
pub const CLIENT_INFORMATION: PacketIds = PacketIds::new(PacketKind::ClientInformation);
pub const CHAT_COMMAND: PacketIds = PacketIds::new(PacketKind::ChatCommand);
pub const CHAT_MESSAGE: PacketIds = PacketIds::new(PacketKind::ChatMessage);
pub const SERVERBOUND_CUSTOM_PAYLOAD: PacketIds =
    PacketIds::new(PacketKind::ServerboundPluginMessage);
pub const COMMAND_SUGGESTION: PacketIds =
    PacketIds::since(PacketKind::CommandSuggestionRequest, 393);

pub const COMMAND_SUGGESTIONS: PacketIds =
    PacketIds::since(PacketKind::CommandSuggestionsResponse, 393);
pub const COMMANDS: PacketIds = PacketIds::new(PacketKind::Commands);
pub const DISCONNECT: PacketIds = PacketIds::new(PacketKind::PlayDisconnect);
pub const SYSTEM_CHAT: PacketIds = PacketIds::new(PacketKind::SystemChat);
pub const CLIENTBOUND_CUSTOM_PAYLOAD: PacketIds =
    PacketIds::since(PacketKind::ClientboundPluginMessage, 47);
pub const START_CONFIGURATION: PacketIds = PacketIds::new(PacketKind::StartConfiguration);
pub const TRANSFER: PacketIds = PacketIds::new(PacketKind::Transfer);

#[cfg(test)]
mod tests {
    use super::*;
    use pumpkin_protocol::java::client::config::CConfigDisconnect;
    use pumpkin_protocol::java::client::play::{
        CCommandSuggestions, CCommands, CCustomPayload, CPlayDisconnect, CStartConfiguration,
        CSystemChatMessage, CTransfer,
    };
    use pumpkin_protocol::java::server::config::{
        SAcknowledgeFinishConfig, SClientInformationConfig, SPluginMessage,
    };
    use pumpkin_protocol::java::server::play::{
        SChatCommand, SChatMessage, SClientInformationPlay, SCommandSuggestion,
        SConfigurationAcknowledged, SCustomPayload,
    };
    use pumpkin_protocol::packet::MultiVersionJavaPacket;

    #[test]
    fn newest_ids_match_pumpkin() {
        fn check<P: MultiVersionJavaPacket>(ids: PacketIds) {
            let newest = JavaMinecraftVersion::V_26_4;
            assert_eq!(
                ids.get(newest),
                Some(P::to_id(newest)),
                "{}",
                std::any::type_name::<P>()
            );
        }

        check::<SClientInformationConfig>(CONFIG_CLIENT_INFORMATION);
        check::<SPluginMessage>(CONFIG_CUSTOM_PAYLOAD);
        check::<SAcknowledgeFinishConfig>(CONFIG_FINISH_ACK);
        check::<CConfigDisconnect>(CONFIG_DISCONNECT);
        check::<SConfigurationAcknowledged>(CONFIGURATION_ACK);
        check::<SClientInformationPlay>(CLIENT_INFORMATION);
        check::<SChatCommand>(CHAT_COMMAND);
        check::<SChatMessage>(CHAT_MESSAGE);
        check::<SCustomPayload>(SERVERBOUND_CUSTOM_PAYLOAD);
        check::<SCommandSuggestion>(COMMAND_SUGGESTION);
        check::<CCommandSuggestions>(COMMAND_SUGGESTIONS);
        check::<CCommands>(COMMANDS);
        check::<CPlayDisconnect>(DISCONNECT);
        check::<CSystemChatMessage>(SYSTEM_CHAT);
        check::<CCustomPayload>(CLIENTBOUND_CUSTOM_PAYLOAD);
        check::<CStartConfiguration>(START_CONFIGURATION);
        check::<CTransfer>(TRANSFER);
    }

    #[test]
    fn ids_match_older_versions() {
        use JavaMinecraftVersion::*;
        let packets = [
            CHAT_MESSAGE,
            CHAT_COMMAND,
            DISCONNECT,
            SYSTEM_CHAT,
            CONFIGURATION_ACK,
        ];
        let cases = [
            (V_1_8, [Some(1), None, Some(64), Some(2), None]),
            (V_1_12_2, [Some(2), None, Some(26), Some(15), None]),
            (V_1_16_4, [Some(3), None, Some(25), Some(14), None]),
            (V_1_19_4, [Some(5), Some(4), Some(26), Some(100), None]),
            (V_1_20_3, [Some(5), Some(4), Some(27), Some(105), Some(11)]),
            (V_1_21_4, [Some(7), Some(5), Some(29), Some(115), Some(14)]),
            (V_1_21_11, [Some(8), Some(6), Some(32), Some(119), Some(15)]),
        ];
        for (version, expected) in cases {
            let actual = packets.map(|ids| ids.get(version));
            assert_eq!(actual, expected, "{version:?}");
        }
    }
}
