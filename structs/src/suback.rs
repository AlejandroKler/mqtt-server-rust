use std::io::{Read, Write};
use std::ops::Sub;
use crate::fixed_header::FixedHeader;
use crate::packet_type::SUBACK_PACKET_TYPE;

pub struct Suback {
    pub code: Vec<u8>
}

impl Suback {
    pub fn write_to(&self, stream: &mut dyn Write) -> std::io::Result<()> {
        self.write_fixed_header(stream)?;
        let mut buf_vector = Vec::new();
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
        for codes in &self.code {
            remaining_length += 1;
        }

        let fixed_header= FixedHeader{
            packet_type: SUBACK_PACKET_TYPE,
            flags: 0,
            remaining_length: remaining_length as u32,
        };
        fixed_header.write_to(stream)?;
        Ok(())
    }

    pub fn read_from(stream: &mut dyn Read, fixedHeader: &FixedHeader) -> std::io::Result<(Suback)> {
        let mut suback = Suback { code: vec![] };
        let mut remaining_length = fixedHeader.remaining_length.clone();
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

    use std::io::Cursor;
    use crate::fixed_header::FixedHeader;
    use crate::publish::Publish;
    use crate::suback::Suback;
    use crate::unsubscribe::{Unsubscribe, UnsubscribeTopic};

    #[test]
    fn parse() {
        let mut stream = &mut Cursor::new(Vec::new());

        // Given
        let fixedHeader = FixedHeader {
            packet_type: 0,
            flags: 0,
            remaining_length: 2
        };

        let packet = Suback {
            code: vec![1, 2]
        };

        // When
        packet.write_to(&mut stream).ok();
        stream.set_position(0);
        FixedHeader::read_from(stream).ok();
        let result = Suback::read_from(stream, &fixedHeader).unwrap();

        // Then
        assert_eq!(packet.code, result.code);
    }
}