use std::sync::OnceLock;

use super::ProtocolVersion;
use super::generated::{PACKET_IDS, RELEASES};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PacketKind {
    Handshake,

    StatusRequest,
    PingRequest,
    StatusResponse,
    PongResponse,

    LoginStart,
    EncryptionResponse,
    LoginPluginResponse,
    LoginAcknowledged,
    LoginDisconnect,
    EncryptionRequest,
    LoginSuccess,
    SetCompression,
    LoginPluginRequest,

    ConfigDisconnect,
    ConfigFinish,
    ConfigKeepAlive,
    ConfigPing,
    ConfigKnownPacks,
    ConfigCodeOfConduct,
    ConfigFinishAck,
    ConfigKeepAliveResponse,
    ConfigPong,
    ConfigKnownPacksResponse,
    ConfigAcceptCodeOfConduct,
    ConfigServerboundPluginMessage,
    ConfigClientboundPluginMessage,
    ConfigClientInformation,

    ChatCommand,
    SignedChatCommand,
    ChatMessage,
    CommandSuggestionRequest,
    ServerboundPluginMessage,
    ConfigurationAcknowledged,
    PlayKeepAliveResponse,
    PlayDisconnect,
    SystemChat,
    Commands,
    CommandSuggestionsResponse,
    ClientboundPluginMessage,
    StartConfiguration,
    Transfer,
    PlayKeepAlive,
    JoinGame,
    Respawn,
    PlayerInfo,
    PlayerInfoRemove,
    BossBar,
    Title,
    ClearTitles,
    ChatAcknowledgement,
    ClientInformation,
}

impl PacketKind {
    pub fn id(self, version: ProtocolVersion) -> Option<i32> {
        match RELEASES.binary_search_by_key(&version.0, |(protocol, _)| *protocol) {
            Ok(release) => known_ids()[release].get(self as usize).copied().flatten(),
            Err(_) => {
                let (_, runs) = PACKET_IDS.iter().find(|(kind, _)| *kind == self)?;
                match runs {
                    [(_, id)] if *id >= 0 => Some(*id),
                    _ => None,
                }
            }
        }
    }
}

fn known_ids() -> &'static [Vec<Option<i32>>] {
    static IDS: OnceLock<Vec<Vec<Option<i32>>>> = OnceLock::new();
    IDS.get_or_init(|| {
        let kinds = PACKET_IDS
            .iter()
            .map(|(kind, _)| *kind as usize + 1)
            .max()
            .unwrap_or(0);
        RELEASES
            .iter()
            .map(|(protocol, _)| {
                let mut ids = vec![None; kinds];
                for (kind, runs) in PACKET_IDS {
                    let idx = runs.partition_point(|(first, _)| first <= protocol);
                    ids[*kind as usize] = idx
                        .checked_sub(1)
                        .and_then(|i| runs.get(i))
                        .map(|(_, id)| *id)
                        .filter(|id| *id >= 0);
                }
                ids
            })
            .collect()
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ids_follow_generated_runs() {
        assert_eq!(PacketKind::SystemChat.id(ProtocolVersion(47)), Some(0x02));
        assert_eq!(
            PacketKind::PlayDisconnect.id(ProtocolVersion(47)),
            Some(0x40)
        );
        assert_eq!(PacketKind::SystemChat.id(ProtocolVersion(769)), Some(0x73));
        assert_eq!(
            PacketKind::PlayDisconnect.id(ProtocolVersion(769)),
            Some(0x1D)
        );
        assert_eq!(PacketKind::SetCompression.id(ProtocolVersion(5)), None);
        assert_eq!(PacketKind::Transfer.id(ProtocolVersion(765)), None);
        assert_eq!(PacketKind::Handshake.id(ProtocolVersion(9999)), Some(0));
        assert_eq!(PacketKind::SystemChat.id(ProtocolVersion(9999)), None);
    }
}
