use crate::remaining_length::from_bytes_to_size;
use crate::remaining_length::write_size_in_stream;
use std::io::{Read, Write};

#[derive(Debug)]
pub struct FixedHeader {
    pub packet_type: u8,
    pub flags: u8,
    pub remaining_length: u32,
}

impl FixedHeader {
    pub fn write_to(&self, stream: &mut dyn Write) -> std::io::Result<()> {
        let mut byte0 = (self.packet_type).to_be_bytes()[0];
        byte0 = byte0 << 4;
        byte0 = byte0 | (self.flags).to_be_bytes()[0];
        stream.write(&byte0.to_be_bytes())?;

        write_size_in_stream(stream, &self.remaining_length);
        Ok(())
    }

    pub fn read_from(stream: &mut dyn Read) -> std::io::Result<FixedHeader> {
        let mut byte_buffer = [0u8; 1];
        stream.read_exact(&mut byte_buffer)?;
        let byte = u8::from_be_bytes(byte_buffer);
        let packet_type = byte >> 4;
        let flags = (byte << 4) >> 4;

        let remaining_length = from_bytes_to_size(stream).expect("Invalid remaining length");

        Ok(FixedHeader {
            packet_type,
            flags,
            remaining_length,
        })
    }
}

#[cfg(test)]
mod tests {

    use crate::fixed_header::FixedHeader;
    use std::io::Cursor;

    #[test]
    fn parse() {
        let mut stream = &mut Cursor::new(Vec::new()); // Create fake stream

        // Given
        let packet = FixedHeader {
            packet_type: 4,
            flags: 3,
            remaining_length: 300,
        };

        // When
        packet.write_to(&mut stream).ok();
        stream.set_position(0); // Restart cursor position in stream
        let result = FixedHeader::read_from(stream).unwrap();

        // Then
        assert_eq!(packet.packet_type, result.packet_type);
        assert_eq!(packet.flags, result.flags);
        assert_eq!(packet.remaining_length, result.remaining_length);
    }
}
