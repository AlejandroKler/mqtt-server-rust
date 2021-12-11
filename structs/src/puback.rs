use std::io::{Read,Write};
use crate::fixed_header::FixedHeader;
use crate::packet_type::PUBACK_PACKET_TYPE;

#[derive(Debug)]
pub struct Puback {
    pub packet_identifier_msb : u8,
    pub packet_identifier_lsb : u8
}

impl Puback {
    pub fn write_to(&self, stream: &mut dyn Write) -> std::io::Result<()> {
        self.write_fixed_header(stream)?;

        let mut buf_vector : Vec<&[u8]> = Vec::new();
        let msb_packet_identifier = (0 as u8).to_be_bytes(); // Length MSB (0)
        let lsb_packet_identifier = (10 as u8).to_be_bytes(); // Length LSB (3)

        buf_vector.push(&msb_packet_identifier);
        buf_vector.push(&lsb_packet_identifier);

        for item in buf_vector {
            stream.write(item)?;
        }

        Ok(())
    }

    fn write_fixed_header(&self, stream: &mut dyn Write) -> std::io::Result<()> {
        let remaining_length = 2; // Variable header
        let fixed_header= FixedHeader {
            packet_type: PUBACK_PACKET_TYPE,
            flags: 0,
            remaining_length: remaining_length as u32,
        };
        fixed_header.write_to(stream)?;
        Ok(())
    }

    pub fn read_from(stream: &mut dyn Read) -> std::io::Result<Puback> {
        let mut buffer = [0u8];
        stream.read_exact(&mut buffer)?;
        let packet_identifier_msb = u8::from_be_bytes(buffer);
        stream.read_exact(&mut buffer)?;
        let packet_identifier_lsb = u8::from_be_bytes(buffer);

        Ok(Puback {
            packet_identifier_msb: packet_identifier_msb,
            packet_identifier_lsb: packet_identifier_lsb
        })
    }
}