use crate::fixed_header::FixedHeader;
use crate::packet_type::SUBACK_PACKET_TYPE;
use std::io::{Read, Write};

#[derive(Debug, PartialEq)]
pub struct Suback {
    pub code: Vec<u8>,
    pub packet_identifier_msb: u8,
    pub packet_identifier_lsb: u8,
}

impl Suback {
    pub fn write_to(&self, stream: &mut dyn Write) -> std::io::Result<()> {
        self.write_fixed_header(stream)?;
        let mut buf_vector = Vec::new();

        let msb = self.packet_identifier_msb.to_be_bytes();
        let lsb = self.packet_identifier_lsb.to_be_bytes();
        stream.write(&msb)?;
        stream.write(&lsb)?;

        for codes in &self.code {
            buf_vector.push(codes.to_be_bytes());
        }

        for value in buf_vector {
            stream.write(&value)?;
        }
        Ok(())
    }

    fn write_fixed_header(&self, stream: &mut dyn Write) -> std::io::Result<()> {
        let mut remaining_length = 2; // Variable header
        for _ in &self.code {
            remaining_length += 1;
        }

        let fixed_header = FixedHeader {
            packet_type: SUBACK_PACKET_TYPE,
            flags: 0,
            remaining_length: remaining_length as u32,
        };
        fixed_header.write_to(stream)?;
        Ok(())
    }

    pub fn read_from(stream: &mut dyn Read, fixed_header: &FixedHeader) -> std::io::Result<Suback> {
        let mut buffer = [0u8];
        let mut remaining_length = fixed_header.remaining_length.clone();
        remaining_length = remaining_length - 2 as u32;

        stream.read_exact(&mut buffer)?;
        let packet_identifier_msb = u8::from_be_bytes(buffer);
        stream.read_exact(&mut buffer)?;
        let packet_identifier_lsb = u8::from_be_bytes(buffer);

        let mut suback = Suback {
            code: vec![],
            packet_identifier_msb,
            packet_identifier_lsb,
        };

        while remaining_length > 0 {
            let mut buffer = [0u8];
            stream.read_exact(&mut buffer)?;
            let code = u8::from_be_bytes(buffer);
            //codes.push(&code);
            suback.code.push(code.clone());

            remaining_length = remaining_length - 1 as u32;
        }

        Ok(suback)
    }
}

#[cfg(test)]
mod tests {

    use crate::fixed_header::FixedHeader;
    use crate::suback::Suback;
    use std::io::Cursor;

    #[test]
    fn parse() {
        let mut stream = &mut Cursor::new(Vec::new());

        // Given
        let fixed_header = FixedHeader {
            packet_type: 0,
            flags: 0,
            remaining_length: 4,
        };

        let packet = Suback {
            code: vec![1, 2],
            packet_identifier_msb: 0,
            packet_identifier_lsb: 10,
        };

        // When
        packet.write_to(&mut stream).ok();
        stream.set_position(0);
        FixedHeader::read_from(stream).ok();
        let result = Suback::read_from(stream, &fixed_header).unwrap();

        // Then
        assert_eq!(packet.code, result.code);
    }
}
