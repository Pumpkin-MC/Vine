use bytes::Bytes;
use pumpkin_protocol::ClientPacket;
use pumpkin_protocol::codec::var_int::VarInt;
use pumpkin_protocol::ser::{NetworkWriteExt, WritingError};
use pumpkin_util::version::JavaMinecraftVersion;

#[derive(Clone, Copy)]
pub struct PacketIds(&'static [(i32, i32)]);

impl PacketIds {
    pub fn get(self, version: JavaMinecraftVersion) -> Option<i32> {
        let protocol = version.protocol_version();
        self.0
            .iter()
            .rev()
            .find(|(first, _)| *first <= protocol)
            .map(|(_, id)| *id)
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

pub const CONFIG_CLIENT_INFORMATION: PacketIds = PacketIds(&[(764, 0)]);
pub const CONFIG_CUSTOM_PAYLOAD: PacketIds = PacketIds(&[(764, 1), (766, 2)]);
pub const CONFIG_FINISH_ACK: PacketIds = PacketIds(&[(764, 2), (766, 3)]);
pub const CONFIG_DISCONNECT: PacketIds = PacketIds(&[(764, 1), (766, 2)]);

#[rustfmt::skip]
pub const CONFIGURATION_ACK: PacketIds = PacketIds(&[
    (764, 11), (766, 12), (768, 14), (771, 15), (775, 16),
]);
#[rustfmt::skip]
pub const CLIENT_INFORMATION: PacketIds = PacketIds(&[
    (4, 21), (107, 4), (335, 5), (338, 4), (477, 5), (759, 7), (760, 8), (761, 7), (762, 8),
    (764, 9), (766, 10), (768, 12), (771, 13), (775, 14),
]);
#[rustfmt::skip]
pub const CHAT_COMMAND: PacketIds = PacketIds(&[
    (759, 3), (760, 4), (768, 5), (771, 6), (775, 7),
]);
#[rustfmt::skip]
pub const CHAT_MESSAGE: PacketIds = PacketIds(&[
    (4, 1), (107, 2), (335, 3), (338, 2), (477, 3), (759, 4), (760, 5), (766, 6), (768, 7),
    (771, 8), (775, 9),
]);
#[rustfmt::skip]
pub const SERVERBOUND_CUSTOM_PAYLOAD: PacketIds = PacketIds(&[
    (47, 23), (107, 9), (335, 10), (338, 9), (393, 10), (477, 11), (755, 10), (759, 12),
    (760, 13), (761, 12), (762, 13), (764, 15), (765, 16), (766, 18), (768, 20), (771, 21),
    (775, 22),
]);
#[rustfmt::skip]
pub const COMMAND_SUGGESTION: PacketIds = PacketIds(&[
    (393, 5), (477, 6), (759, 8), (760, 9), (761, 8), (762, 9), (764, 10), (766, 11), (768, 13),
    (771, 14), (775, 15),
]);

#[rustfmt::skip]
pub const COMMAND_SUGGESTIONS: PacketIds = PacketIds(&[
    (393, 16), (573, 17), (735, 16), (751, 15), (755, 17), (759, 14), (761, 13), (762, 15),
    (764, 16), (770, 15),
]);
#[rustfmt::skip]
pub const COMMANDS: PacketIds = PacketIds(&[
    (393, 17), (573, 18), (735, 17), (751, 16), (755, 18), (759, 15), (761, 14), (762, 16),
    (764, 17), (770, 16),
]);
#[rustfmt::skip]
pub const DISCONNECT: PacketIds = PacketIds(&[
    (4, 64), (107, 26), (393, 27), (477, 26), (573, 27), (735, 26), (751, 25), (755, 26),
    (759, 23), (760, 25), (761, 23), (762, 26), (764, 27), (766, 29), (770, 28), (773, 32),
]);
#[rustfmt::skip]
pub const SYSTEM_CHAT: PacketIds = PacketIds(&[
    (4, 2), (107, 15), (393, 14), (573, 15), (735, 14), (755, 15), (759, 95), (760, 98),
    (761, 96), (762, 100), (764, 103), (765, 105), (766, 108), (768, 115), (770, 114),
    (773, 119), (775, 121), (777, 124),
]);
#[rustfmt::skip]
pub const CLIENTBOUND_CUSTOM_PAYLOAD: PacketIds = PacketIds(&[
    (47, 63), (107, 24), (393, 25), (477, 24), (573, 25), (735, 24), (751, 23), (755, 24),
    (759, 21), (760, 22), (761, 21), (762, 23), (764, 24), (766, 25), (770, 24),
]);
#[rustfmt::skip]
pub const START_CONFIGURATION: PacketIds = PacketIds(&[
    (764, 101), (765, 103), (766, 105), (768, 112), (770, 111), (773, 116), (775, 118),
    (777, 120),
]);
#[rustfmt::skip]
pub const TRANSFER: PacketIds = PacketIds(&[
    (766, 115), (768, 122), (773, 127), (775, 129), (777, 132),
]);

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
            let newest = JavaMinecraftVersion::V_26_3;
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
    fn older_versions_use_their_own_ids() {
        assert_eq!(CHAT_COMMAND.get(JavaMinecraftVersion::V_1_18_2), None);
        assert_eq!(CHAT_COMMAND.get(JavaMinecraftVersion::V_1_20_3), Some(4));
        assert_eq!(CHAT_COMMAND.get(JavaMinecraftVersion::V_1_21_4), Some(5));
        assert_eq!(DISCONNECT.get(JavaMinecraftVersion::V_1_8), Some(64));

        let transfer = CTransfer::new("a", VarInt(1));
        let bytes = TRANSFER
            .serialize(&transfer, &JavaMinecraftVersion::V_1_21_4)
            .unwrap();
        assert_eq!(bytes[..], [122, 1, b'a', 1]);
        assert!(
            TRANSFER
                .serialize(&transfer, &JavaMinecraftVersion::V_1_20_3)
                .is_err()
        );
    }
}
