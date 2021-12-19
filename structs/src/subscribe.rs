use crate::{
    fixed_header::FixedHeader, packet_type::SUBSCRIBE_PACKET_TYPE, utils::read_string_from_stream,
};
use std::io::{Read, Write};

#[derive(Debug, PartialEq)]
pub struct Subscribe {
    pub payload: Vec<SubscribeTopic>,
    pub packet_identifier_msb: u8,
    pub packet_identifier_lsb: u8,
}

#[derive(Debug, PartialEq)]
pub struct SubscribeTopic {
    pub topic_filter: String,
    pub qos: u8,
}

impl Subscribe {
    pub fn write_to(&self, stream: &mut dyn Write) -> std::io::Result<()> {
        self.write_fixed_header(stream)?;

        let packet_identifier_msb = self.packet_identifier_msb.to_be_bytes();
        let packet_identifier_lsb = self.packet_identifier_lsb.to_be_bytes();
        stream.write(&packet_identifier_msb)?;
        stream.write(&packet_identifier_lsb)?;

        for subscribe_topic in &self.payload {
            subscribe_topic
                .write_to(stream)
                .expect("Error al leer el protocolo");
        }
        Ok(())
    }

    fn write_fixed_header(&self, stream: &mut dyn Write) -> std::io::Result<()> {
        let mut remaining_length = 2; // Variable header
        for subscribe_topic in &self.payload {
            remaining_length += subscribe_topic.size();
        }

        let fixed_header = FixedHeader {
            packet_type: SUBSCRIBE_PACKET_TYPE,
            flags: 0,
            remaining_length: remaining_length as u32,
        };
        fixed_header.write_to(stream)?;
        Ok(())
    }

    pub fn read_from(
        stream: &mut dyn Read,
        fixed_header: &FixedHeader,
    ) -> std::io::Result<Subscribe> {
        let mut buffer = [0u8];
        let mut payload: Vec<SubscribeTopic> = Vec::new();
        let mut remaining_length = fixed_header.remaining_length.clone();

        stream.read_exact(&mut buffer)?;
        let packet_identifier_msb = u8::from_be_bytes(buffer);
        stream.read_exact(&mut buffer)?;
        let packet_identifier_lsb = u8::from_be_bytes(buffer);

        remaining_length -= 2; // variable header
        while remaining_length > 0 {
            let subscribe_topic = SubscribeTopic::read_from(stream)?;
            remaining_length = remaining_length - subscribe_topic.size() as u32;
            payload.push(subscribe_topic);
        }
        Ok(Subscribe {
            payload,
            packet_identifier_msb,
            packet_identifier_lsb,
        })
    }
}

impl SubscribeTopic {
    pub fn write_to(&self, stream: &mut dyn Write) -> std::io::Result<()> {
        let msb = (0 as u8).to_be_bytes(); // Length MSB (0)
        let lsb = (self.topic_filter.as_bytes().len() as u8).to_be_bytes(); // Length LSB (3)
        let topic = self.topic_filter.as_bytes();
        let qos = (self.qos as u8).to_be_bytes();

        stream.write(&msb)?;
        stream.write(&lsb)?;
        stream.write(&topic)?;
        stream.write(&qos)?;

        Ok(())
    }

    pub fn read_from(stream: &mut dyn Read) -> std::io::Result<SubscribeTopic> {
        let mut buffer = [0u8];
        stream.read_exact(&mut buffer)?;
        stream.read_exact(&mut buffer)?;
        let topic_length = u8::from_be_bytes(buffer);

        // Leo nombre del tópico
        let topic = read_string_from_stream(stream, topic_length);

        stream.read_exact(&mut buffer)?;
        let qos = u8::from_be_bytes(buffer);

        Ok(SubscribeTopic {
            topic_filter: topic,
            qos,
        })
    }

    pub fn size(&self) -> usize {
        return self.topic_filter.len() + 3;
    }
}

#[cfg(test)]
mod tests {

    use crate::fixed_header::FixedHeader;
    use crate::subscribe::{Subscribe, SubscribeTopic};
    use std::io::Cursor;

    #[test]
    fn parse() {
        let mut stream = &mut Cursor::new(Vec::new());

        // Given
        let fixed_header = FixedHeader {
            packet_type: 0,
            flags: 0,
            remaining_length: 12,
        };

        let subscribe_topic = SubscribeTopic {
            topic_filter: "asd/asd".to_string(),
            qos: 1,
        };

        let mut subscribe_topic_vector = Vec::new();

        subscribe_topic_vector.push(subscribe_topic);

        let packet = Subscribe {
            payload: subscribe_topic_vector,
            packet_identifier_msb: 0,
            packet_identifier_lsb: 10,
        };

        // When
        packet.write_to(&mut stream).ok();
        stream.set_position(0);
        FixedHeader::read_from(stream).ok();
        let result = Subscribe::read_from(stream, &fixed_header).unwrap();

        // Then
        assert_eq!(packet.payload, result.payload);
    }
}
