use crate::fixed_header::FixedHeader;
use crate::packet_type::PUBLISH_PACKET_TYPE;
use crate::utils::read_encoded_string;
use std::io::{Read, Write};

#[derive(Debug)]
pub struct Publish {
    pub dup_flag: bool,
    pub qos: u8,
    pub retain_flag: bool,
    pub topic_name: String,
    pub packet_identifier_msb: u8,
    pub packet_identifier_lsb: u8,
    pub payload: Vec<u8>,
}

impl Publish {
    pub fn write_to(&self, stream: &mut dyn Write) -> std::io::Result<()> {
        self.write_fixed_header(stream)?;

        let mut buf_vector: Vec<&[u8]> = Vec::new();
        let msb = 0_u8.to_be_bytes(); // Length MSB (0)
        let lsb = (self.topic_name.len() as u8).to_be_bytes(); // Length LSB (3)
        let topic = self.topic_name.as_bytes();
        let msb_packet_identifier = (self.packet_identifier_msb).to_be_bytes(); // Length MSB (0)
        let lsb_packet_identifier = (self.packet_identifier_lsb).to_be_bytes(); // Length LSB (3)

        buf_vector.push(&msb);
        buf_vector.push(&lsb);
        buf_vector.push(topic);
        if self.qos > 0 {
            buf_vector.push(&msb_packet_identifier);
            buf_vector.push(&lsb_packet_identifier);
        }
        buf_vector.push(&self.payload);

        for item in buf_vector {
            stream.write_all(item)?;
        }

        Ok(())
    }

    fn write_fixed_header(&self, stream: &mut dyn Write) -> std::io::Result<()> {
        let mut remaining_length = self.topic_name.len() + 2 + self.payload.len();
        if self.qos > 0 {
            remaining_length += 2;
        }

        let mut flags = 0_u8;
        if self.dup_flag {
            flags += 8;
        }
        if self.retain_flag {
            flags += 1;
        }
        if self.qos == 1 {
            flags += 2;
        }

        let fixed_header = FixedHeader {
            packet_type: PUBLISH_PACKET_TYPE,
            flags,
            remaining_length: remaining_length as u32,
        };
        fixed_header.write_to(stream)?;
        Ok(())
    }

    pub fn read_from(
        stream: &mut dyn Read,
        fixed_header: &FixedHeader,
    ) -> std::io::Result<Publish> {
        let byte = fixed_header.flags as u8;

        let dup_flag = (byte >> 3) != 0;
        let qos = (byte << 5) >> 6;
        let retain = ((byte << 7) >> 7) != 0;

        let topic = read_encoded_string(stream);
        let mut payload_length = fixed_header.remaining_length - topic.as_bytes().len() as u32 - 2;

        let mut packet_identifier_msb = 0;
        let mut packet_identifier_lsb = 0;
        if qos > 0 {
            let mut buffer = [0u8];
            stream.read_exact(&mut buffer)?;
            packet_identifier_msb = u8::from_be_bytes(buffer);
            stream.read_exact(&mut buffer)?;
            packet_identifier_lsb = u8::from_be_bytes(buffer);
            payload_length -= 2;
        }

        let mut payload_buf = vec![0; payload_length.try_into().unwrap()];
        stream.read_exact(&mut payload_buf)?;
        let payload = payload_buf.clone();

        Ok(Publish {
            dup_flag,
            qos,
            retain_flag: retain,
            topic_name: topic,
            packet_identifier_msb,
            packet_identifier_lsb,
            payload,
        })
    }
}

#[cfg(test)]
mod tests {

    use crate::fixed_header::FixedHeader;
    use crate::publish::Publish;
    use std::io::Cursor;
    use crate::utils::create_packet_identifier;

    #[test]
    fn parse() {
        let mut stream = &mut Cursor::new(Vec::new()); // Create fake stream

        let (msb, lsb) = create_packet_identifier();
        let packet = Publish {
            dup_flag: true,
            qos: 1,
            retain_flag: false,
            topic_name: "test/topic".to_string(),
            packet_identifier_msb: msb,
            packet_identifier_lsb: lsb,
            payload: vec![1, 2, 3, 4],
        };

        // Given
        let fixed_header = FixedHeader {
            packet_type: 0,
            flags: 10,
            remaining_length: (packet.topic_name.len() + 4 + packet.payload.len()) as u32, // topic + bytes + payload
        };

        // When
        packet.write_to(&mut stream).ok();
        stream.set_position(0); // Restart cursor position in stream
        FixedHeader::read_from(stream).ok();
        let result = Publish::read_from(stream, &fixed_header).unwrap();

        // Then
        assert_eq!(packet.dup_flag, result.dup_flag);
        assert_eq!(packet.qos, result.qos);
        assert_eq!(packet.retain_flag, result.retain_flag);
        assert_eq!(packet.topic_name, result.topic_name);
        assert_eq!(packet.payload, result.payload);
        assert_eq!(packet.packet_identifier_msb, result.packet_identifier_msb);
        assert_eq!(packet.packet_identifier_lsb, result.packet_identifier_lsb);
    }
}
