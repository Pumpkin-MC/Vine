//! Packet ids of the Java 1.7 / 1.8 protocols (protocol 47 and below).
//!
//! The packet ids of `pumpkin-protocol` are those of the newest game version for
//! every client version, so the proxy has to bring its own for old clients.
//! Without them a 1.8 client is kicked at once (the backend's "entity
//! properties" packet, id 0x20, looks like the 26.x "disconnect"), and every
//! packet the proxy writes itself (kicks, chat) reaches the client under a wrong
//! id and breaks its connection.
//!
//! The ids are the same in 1.7.x and 1.8.x for the packets used here.

use bytes::Bytes;
use pumpkin_protocol::ClientPacket;
use pumpkin_protocol::codec::var_int::VarInt;
use pumpkin_protocol::java::client::play::{CPlayDisconnect, CSystemChatMessage};
use pumpkin_protocol::ser::{NetworkWriteExt, WritingError};
use pumpkin_util::version::JavaMinecraftVersion;

/// An id that no packet has: the packet does not exist in this version.
pub const NONE: i32 = -1;
/// Clientbound `Chat Message`.
pub const CHAT: i32 = 0x02;
/// Clientbound `Plugin Message`.
pub const PLUGIN_MESSAGE: i32 = 0x3F;
/// Clientbound `Disconnect`.
pub const DISCONNECT: i32 = 0x40;
/// Clientbound `Join Game`.
pub const JOIN_GAME: i32 = 0x01;
/// Clientbound `Respawn`.
pub const RESPAWN: i32 = 0x07;
/// Serverbound `Chat Message` (commands too: there is no separate packet).
pub const SERVERBOUND_CHAT: i32 = 0x01;
/// Serverbound `Client Settings`.
pub const SERVERBOUND_CLIENT_SETTINGS: i32 = 0x15;
/// Serverbound `Plugin Message`.
pub const SERVERBOUND_PLUGIN_MESSAGE: i32 = 0x17;

/// Clients of 1.8 and older, whose packet ids differ from the table of the library.
#[must_use]
pub fn is_legacy(version: JavaMinecraftVersion) -> bool {
    version >= JavaMinecraftVersion::V_1_7_2 && version <= JavaMinecraftVersion::V_1_8
}

/// `modern` for a current client, `old` for a legacy one.
#[must_use]
pub fn pick(version: JavaMinecraftVersion, modern: i32, old: i32) -> i32 {
    if is_legacy(version) { old } else { modern }
}

/// Packet ids of one protocol version, for the packets the proxy reads or writes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Ids {
    pub disconnect: i32,
    pub chat: i32,
    pub tab_complete: i32,
    pub commands: i32,
    pub custom_payload: i32,
    pub start_configuration: i32,
    pub transfer: i32,
    pub config_disconnect: i32,
    pub sb_chat: i32,
    pub sb_chat_command: i32,
    pub sb_settings: i32,
    pub sb_tab_complete: i32,
    pub sb_custom_payload: i32,
    pub sb_configuration_ack: i32,
    pub sb_config_settings: i32,
    pub sb_config_custom_payload: i32,
    pub sb_config_finish: i32,
}

/// `(first protocol number, ids)`, generated from minecraft-data (PrismarineJS).
/// Order: see the fields of [`Ids`]. A row holds until the next one starts.
const TABLE: &[(i32, [i32; 17])] = &[
    (4, [64, 2, 58, -1, 63, -1, -1, -1, 1, -1, 21, 20, 23, -1, -1, -1, -1]),
    (107, [26, 15, 14, -1, 24, -1, -1, -1, 2, -1, 4, 1, 9, -1, -1, -1, -1]),
    (335, [26, 15, 14, -1, 24, -1, -1, -1, 3, -1, 5, 2, 10, -1, -1, -1, -1]),
    (338, [26, 15, 14, -1, 24, -1, -1, -1, 2, -1, 4, 1, 9, -1, -1, -1, -1]),
    (393, [27, 14, 16, 17, 25, -1, -1, -1, 2, -1, 4, 5, 10, -1, -1, -1, -1]),
    (477, [26, 14, 16, 17, 24, -1, -1, -1, 3, -1, 5, 6, 11, -1, -1, -1, -1]),
    (573, [27, 15, 17, 18, 25, -1, -1, -1, 3, -1, 5, 6, 11, -1, -1, -1, -1]),
    (735, [26, 14, 16, 17, 24, -1, -1, -1, 3, -1, 5, 6, 11, -1, -1, -1, -1]),
    (751, [25, 14, 15, 16, 23, -1, -1, -1, 3, -1, 5, 6, 11, -1, -1, -1, -1]),
    (755, [26, 15, 17, 18, 24, -1, -1, -1, 3, -1, 5, 6, 10, -1, -1, -1, -1]),
    (759, [23, 95, 14, 15, 21, -1, -1, -1, 4, 3, 7, 8, 12, -1, -1, -1, -1]),
    (760, [25, 98, 14, 15, 22, -1, -1, -1, 5, 4, 8, 9, 13, -1, -1, -1, -1]),
    (761, [23, 96, 13, 14, 21, -1, -1, -1, 5, 4, 7, 8, 12, -1, -1, -1, -1]),
    (762, [26, 100, 15, 16, 23, -1, -1, -1, 5, 4, 8, 9, 13, -1, -1, -1, -1]),
    (764, [27, 103, 16, 17, 24, 101, -1, 1, 5, 4, 9, 10, 15, 11, 0, 1, 2]),
    (765, [27, 105, 16, 17, 24, 103, -1, 1, 5, 4, 9, 10, 16, 11, 0, 1, 2]),
    (766, [29, 108, 16, 17, 25, 105, 115, 2, 6, 4, 10, 11, 18, 12, 0, 2, 3]),
    (768, [29, 115, 16, 17, 25, 112, 122, 2, 7, 5, 12, 13, 20, 14, 0, 2, 3]),
    (770, [28, 114, 15, 16, 24, 111, 122, 2, 7, 5, 12, 13, 20, 14, 0, 2, 3]),
    (771, [28, 114, 15, 16, 24, 111, 122, 2, 8, 6, 13, 14, 21, 15, 0, 2, 3]),
    (773, [32, 119, 15, 16, 24, 116, 127, 2, 8, 6, 13, 14, 21, 15, 0, 2, 3]),
    (775, [32, 121, 15, 16, 24, 118, 129, 2, 9, 7, 14, 15, 22, 16, 0, 2, 3]),
];

/// The ids of a version, or `None` for versions whose ids are those of the library (26.3).
#[must_use]
pub fn ids(version: JavaMinecraftVersion) -> Option<Ids> {
    let protocol = version.protocol_version();
    if !(4..776).contains(&protocol) {
        return None;
    }
    let row = TABLE.iter().rev().find(|(from, _)| protocol >= *from)?.1;
    Some(Ids {
        disconnect: row[0],
        chat: row[1],
        tab_complete: row[2],
        commands: row[3],
        custom_payload: row[4],
        start_configuration: row[5],
        transfer: row[6],
        config_disconnect: row[7],
        sb_chat: row[8],
        sb_chat_command: row[9],
        sb_settings: row[10],
        sb_tab_complete: row[11],
        sb_custom_payload: row[12],
        sb_configuration_ack: row[13],
        sb_config_settings: row[14],
        sb_config_custom_payload: row[15],
        sb_config_finish: row[16],
    })
}

/// Id for `version`: from the table, or `library` for the newest versions.
#[must_use]
pub fn id_or(version: JavaMinecraftVersion, pick_id: impl Fn(&Ids) -> i32, library: i32) -> i32 {
    ids(version).map_or(library, |i| pick_id(&i))
}

/// Serialize with the id of the version when the table has one.
pub fn write<P: ClientPacket + ?Sized>(
    packet: &P,
    version: &JavaMinecraftVersion,
    pick_id: impl Fn(&Ids) -> i32,
) -> Result<Bytes, WritingError> {
    match ids(*version).map(|i| pick_id(&i)) {
        Some(id) if id >= 0 => with_id(packet, version, id),
        _ => packet.serialize_packet(version),
    }
}

/// The packet under an id of our choice.
pub fn with_id<P: ClientPacket + ?Sized>(
    packet: &P,
    version: &JavaMinecraftVersion,
    id: i32,
) -> Result<Bytes, WritingError> {
    let mut buf = Vec::new();
    buf.write_var_int(&VarInt(id))?;
    packet.write_packet_data(&mut buf, version)?;
    Ok(buf.into())
}

/// A chat message for the client, under the id of its version.
pub fn chat(packet: &CSystemChatMessage<'_>, version: &JavaMinecraftVersion) -> Result<Bytes, WritingError> {
    write(packet, version, |i| i.chat)
}

/// A kick for the client, under the id of its version.
pub fn disconnect(packet: &CPlayDisconnect<'_>, version: &JavaMinecraftVersion) -> Result<Bytes, WritingError> {
    write(packet, version, |i| i.disconnect)
}

/// A plugin message for the client, under the id of its version.
pub fn plugin_message(
    packet: &pumpkin_protocol::java::client::play::CCustomPayload<'_>,
    version: &JavaMinecraftVersion,
) -> Result<Bytes, WritingError> {
    write(packet, version, |i| i.custom_payload)
}

/// Reads a `VarInt` at the start of `data`: the value and the bytes it took.
fn var_int(data: &[u8]) -> Option<(usize, usize)> {
    let mut value = 0usize;
    for (i, byte) in data.iter().take(5).enumerate() {
        value |= usize::from(byte & 0x7F) << (7 * i);
        if byte & 0x80 == 0 {
            return Some((value, i + 1));
        }
    }
    None
}

fn respawn(dimension: i32, difficulty: u8, game_mode: u8, level_type: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(12 + level_type.len());
    // The id and the length of the level type are single bytes for any real value.
    let _ = VarInt(RESPAWN).encode(&mut out);
    out.extend_from_slice(&dimension.to_be_bytes());
    out.push(difficulty);
    out.push(game_mode);
    let _ = VarInt(i32::try_from(level_type.len()).unwrap_or(0)).encode(&mut out);
    out.extend_from_slice(level_type);
    out
}

/// What an old client needs after the `Join Game` of a second backend: a `Respawn` into another
/// dimension and one back into the real one. Only a change of dimension makes the 1.8 client
/// forget that it was done loading terrain (`doneLoadingTerrain`), and without that it stays on
/// the "Downloading terrain" screen although the server has put the player in the world.
///
/// `join` is the payload of the `Join Game` (1.7 / 1.8: entity id, game mode, dimension,
/// difficulty, max players, level type...).
#[must_use]
pub fn respawns_after_join(join: &[u8]) -> Option<[Vec<u8>; 2]> {
    let game_mode = *join.get(4)?;
    let dimension = i32::from(i8::from_be_bytes([*join.get(5)?]));
    let difficulty = *join.get(6)?;
    let (len, used) = var_int(join.get(8..)?)?;
    let start = 8 + used;
    let level_type = join.get(start..start.checked_add(len)?)?;
    let other = if dimension == 0 { -1 } else { 0 };
    Some([respawn(other, difficulty, game_mode, level_type), respawn(dimension, difficulty, game_mode, level_type)])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn legacy_versions_are_1_8_and_older() {
        assert!(is_legacy(JavaMinecraftVersion::V_1_7_2));
        assert!(is_legacy(JavaMinecraftVersion::V_1_8));
        assert!(!is_legacy(JavaMinecraftVersion::V_1_12));
    }

    #[test]
    fn join_game_gives_two_respawns() {
        // entity id 7, survival, overworld, normal, 20 players, "default", no reduced debug info
        let mut join = vec![0, 0, 0, 7, 0, 0, 1, 20, 7];
        join.extend_from_slice(b"default");
        join.push(0);
        let [away, back] = respawns_after_join(&join).expect("respawns");
        assert_eq!(away, [&[0x07u8, 0xFF, 0xFF, 0xFF, 0xFF, 1, 0, 7][..], &b"default"[..]].concat());
        assert_eq!(back, [&[0x07u8, 0, 0, 0, 0, 1, 0, 7][..], &b"default"[..]].concat());
        assert!(respawns_after_join(&join[..6]).is_none());
    }

    #[test]
    fn legacy_chat_and_kick_use_their_own_ids() {
        let text = pumpkin_util::text::TextComponent::text("hi");
        let v = JavaMinecraftVersion::V_1_8;
        let bytes = chat(&CSystemChatMessage::new(&text, false), &v).expect("chat");
        assert_eq!(bytes.first().copied(), Some(0x02));
        let bytes = disconnect(&CPlayDisconnect::new(&text), &v).expect("disconnect");
        assert_eq!(bytes.first().copied(), Some(0x40));
    }

    #[test]
    fn table_has_known_ids() {
        let v18 = ids(JavaMinecraftVersion::V_1_8).unwrap();
        assert_eq!((v18.chat, v18.disconnect, v18.sb_chat), (0x02, 0x40, 0x01));
        let v121 = ids(JavaMinecraftVersion::V_1_21).unwrap();
        assert_eq!((v121.disconnect, v121.sb_chat_command, v121.config_disconnect), (29, 4, 2));
        assert!(ids(JavaMinecraftVersion::V_26_3).is_none());
        assert_eq!(ids(JavaMinecraftVersion::V_1_12_2).unwrap().sb_chat, 2);
    }
}
