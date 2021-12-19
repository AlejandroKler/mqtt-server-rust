use crate::{
    fixed_header::FixedHeader, packet_type::UNSUBSCRIBE_PACKET_TYPE, utils::read_string_from_stream,
};
use std::io::{Read, Write};

#[derive(Debug, PartialEq)]
pub struct Unsubscribe {
    pub payload: Vec<UnsubscribeTopic>,
    pub packet_identifier_msb: u8,
    pub packet_identifier_lsb: u8,
}

#[derive(Debug, PartialEq)]
pub struct UnsubscribeTopic {
    pub topic_filter: String,
}

impl Unsubscribe {
    pub fn write_to(&self, stream: &mut dyn Write) -> std::io::Result<()> {
        self.write_fixed_header(stream)?;

        let packet_identifier_msb = self.packet_identifier_msb.to_be_bytes();
        let packet_identifier_lsb = self.packet_identifier_lsb.to_be_bytes();
        stream.write(&packet_identifier_msb)?;
        stream.write(&packet_identifier_lsb)?;

        for unsubscribe_topic in &self.payload {
            unsubscribe_topic
                .write_to(stream)
                .expect("Error al leer el protocolo");
        }
        Ok(())
    }

    fn write_fixed_header(&self, stream: &mut dyn Write) -> std::io::Result<()> {
        let mut remaining_length = 2; // Variable header
        for unsubscribe_topic in &self.payload {
            remaining_length += 3 + unsubscribe_topic.topic_filter.len();
        }

        let fixed_header = FixedHeader {
            packet_type: UNSUBSCRIBE_PACKET_TYPE,
            flags: 0,
            remaining_length: remaining_length as u32,
        };
        fixed_header.write_to(stream)?;
        Ok(())
    }

    pub fn read_from(
        stream: &mut dyn Read,
        fixed_header: &FixedHeader,
    ) -> std::io::Result<Unsubscribe> {
        let mut buffer = [0u8];
        stream.read_exact(&mut buffer)?;
        let packet_identifier_msb = u8::from_be_bytes(buffer);
        stream.read_exact(&mut buffer)?;
        let packet_identifier_lsb = u8::from_be_bytes(buffer);

        let mut payload: Vec<UnsubscribeTopic> = Vec::new();

        let mut remaining_length = fixed_header.remaining_length.clone();
        remaining_length -= 2; // variable header + msb + lsb
        while remaining_length > 0 {
            let unsubscribe_topic = UnsubscribeTopic::read_from(stream)?;
            remaining_length = remaining_length - unsubscribe_topic.size() as u32;
            payload.push(unsubscribe_topic);
        }

        Ok(Unsubscribe {
            payload,
            packet_identifier_msb,
            packet_identifier_lsb,
        })
    }
}

impl UnsubscribeTopic {
    pub fn write_to(&self, stream: &mut dyn Write) -> std::io::Result<()> {
        let msb = (0 as u8).to_be_bytes();
        let lsb = (self.topic_filter.len() as u8).to_be_bytes();
        stream.write(&msb)?;
        stream.write(&lsb)?;

        stream.write(&self.topic_filter.as_bytes())?;

        Ok(())
    }

    pub fn read_from(stream: &mut dyn Read) -> std::io::Result<UnsubscribeTopic> {
        let mut buffer = [0u8];
        stream.read_exact(&mut buffer)?;
        stream.read_exact(&mut buffer)?;
        let topic_length = u8::from_be_bytes(buffer);

        // Leo nombre del tópico
        let topic = read_string_from_stream(stream, topic_length);

        Ok(UnsubscribeTopic {
            topic_filter: topic,
        })
    }

    pub fn size(&self) -> usize {
        return self.topic_filter.len() + 2;
    }
}

#[cfg(test)]
mod tests {

    use crate::fixed_header::FixedHeader;
    use crate::unsubscribe::{Unsubscribe, UnsubscribeTopic};
    use std::io::Cursor;

    #[test]
    fn parse() {
        let mut stream = &mut Cursor::new(Vec::new());

        // Given
        let fixed_header = FixedHeader {
            packet_type: 10,
            flags: 0,
            remaining_length: (2 + 9 + 9),
        };

        let unsubscribe_topic_1 = UnsubscribeTopic {
            topic_filter: "topic/1".to_string(),
        };

        let unsubscribe_topic_2 = UnsubscribeTopic {
            topic_filter: "topic/2".to_string(),
        };

        let mut payload = Vec::new();
        payload.push(unsubscribe_topic_1);
        payload.push(unsubscribe_topic_2);

        let packet = Unsubscribe {
            payload: payload,
            packet_identifier_msb: 0,
            packet_identifier_lsb: 10,
        };

        // When
        packet.write_to(&mut stream).ok();
        stream.set_position(0);
        FixedHeader::read_from(stream).ok();
        let result = Unsubscribe::read_from(stream, &fixed_header).unwrap();

        // Then
        assert_eq!(packet.payload, result.payload);
    }
}
