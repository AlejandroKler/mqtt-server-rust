use crate::fixed_header::FixedHeader;
use crate::packet_type::UNSUB_ACK_PACKET_TYPE;
use std::io::{Read, Write};

#[derive(Debug)]
pub struct Unsuback {
    pub packet_identifier_msb: u8,
    pub packet_identifier_lsb: u8,
}

impl Unsuback {
    pub fn write_to(&self, stream: &mut dyn Write) -> std::io::Result<()> {
        self.write_fixed_header(stream)?;

        let msb = self.packet_identifier_msb.to_be_bytes();
        let lsb = self.packet_identifier_lsb.to_be_bytes();
        stream.write_all(&msb)?;
        stream.write_all(&lsb)?;

        Ok(())
    }

    fn write_fixed_header(&self, stream: &mut dyn Write) -> std::io::Result<()> {
        let remaining_length = 2; // Variable header
        let fixed_header = FixedHeader {
            packet_type: UNSUB_ACK_PACKET_TYPE,
            flags: 0,
            remaining_length: remaining_length as u32,
        };
        fixed_header.write_to(stream)?;
        Ok(())
    }

    pub fn read_from(stream: &mut dyn Read) -> std::io::Result<Unsuback> {
        let mut buffer = [0u8];
        stream.read_exact(&mut buffer)?;
        let packet_identifier_msb = u8::from_be_bytes(buffer);
        stream.read_exact(&mut buffer)?;
        let packet_identifier_lsb = u8::from_be_bytes(buffer);
        Ok(Unsuback {
            packet_identifier_msb,
            packet_identifier_lsb,
        })
    }
}
