use std::io::{Read, Write};

use crate::{fixed_header::FixedHeader, packet_type::PING_REQ_PACKET_TYPE};

#[derive(Debug)]
pub struct Pingreq {}

impl Pingreq {
    pub fn write_to(&self, stream: &mut dyn Write) -> std::io::Result<()> {
        self.write_fixed_header(stream)?;
        Ok(())
    }

    fn write_fixed_header(&self, stream: &mut dyn Write) -> std::io::Result<()> {
        let fixed_header = FixedHeader {
            packet_type: PING_REQ_PACKET_TYPE,
            flags: 0,
            remaining_length: 0,
        };
        fixed_header.write_to(stream)?;
        Ok(())
    }

    pub fn read_from(_stream: &mut dyn Read) -> std::io::Result<Pingreq> {
        Ok(Pingreq {})
    }
}
