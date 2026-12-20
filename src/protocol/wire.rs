use super::ProtocolError;

const SEGMENT_BITS: u32 = 0x7F;
const CONTINUE_BIT: u8 = 0x80;

fn eof(what: &str) -> ProtocolError {
    ProtocolError::Malformed(format!("unexpected end of packet while reading {what}"))
}

pub fn varint_len(value: i32) -> usize {
    let value = value as u32;
    match value {
        0..=0x7F => 1,
        0x80..=0x3FFF => 2,
        0x4000..=0x1F_FFFF => 3,
        0x20_0000..=0x0FFF_FFFF => 4,
        _ => 5,
    }
}

pub trait ReadExt {
    fn read_u8(&mut self) -> Result<u8, ProtocolError>;

    fn read_varint(&mut self) -> Result<i32, ProtocolError> {
        let mut value: u32 = 0;
        for i in 0..5 {
            let byte = self.read_u8().map_err(|_| eof("VarInt"))?;
            value |= (u32::from(byte) & SEGMENT_BITS) << (7 * i);
            if byte & CONTINUE_BIT == 0 {
                return Ok(value as i32);
            }
        }
        Err(ProtocolError::Malformed("VarInt is too long".into()))
    }
}

impl ReadExt for &[u8] {
    fn read_u8(&mut self) -> Result<u8, ProtocolError> {
        let (&byte, rest) = self.split_first().ok_or_else(|| eof("byte"))?;
        *self = rest;
        Ok(byte)
    }
}

pub trait WriteExt {
    fn write_u8(&mut self, value: u8);

    fn write_varint(&mut self, value: i32) {
        let mut value = value as u32;
        loop {
            if value & !SEGMENT_BITS == 0 {
                self.write_u8(value as u8);
                return;
            }
            self.write_u8((value & SEGMENT_BITS) as u8 | CONTINUE_BIT);
            value >>= 7;
        }
    }
}

impl WriteExt for Vec<u8> {
    fn write_u8(&mut self, value: u8) {
        self.push(value);
    }
}

impl WriteExt for bytes::BytesMut {
    fn write_u8(&mut self, value: u8) {
        self.extend_from_slice(&[value]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_varint_round_trip() {
        for value in [
            0,
            1,
            127,
            128,
            255,
            25565,
            2_097_151,
            i32::MAX,
            -1,
            i32::MIN,
        ] {
            let mut buf = Vec::new();
            buf.write_varint(value);
            assert_eq!(buf.len(), varint_len(value), "length of {value}");
            let mut cur = &buf[..];
            assert_eq!(cur.read_varint().unwrap(), value);
            assert!(cur.is_empty());
        }
    }

    #[test]
    fn test_varint_known_encodings() {
        let mut buf = Vec::new();
        buf.write_varint(300);
        assert_eq!(buf, [0xAC, 0x02]);

        let mut buf = Vec::new();
        buf.write_varint(-1);
        assert_eq!(buf, [0xFF, 0xFF, 0xFF, 0xFF, 0x0F]);
    }

    #[test]
    fn test_varint_rejects_overlong_encoding() {
        let mut cur: &[u8] = &[0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0x01];
        assert!(cur.read_varint().is_err());
    }
}
