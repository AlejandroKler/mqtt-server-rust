use crate::{fixed_header::FixedHeader, packet_type::UNSUBSCRIBE_PACKET_TYPE, utils::read_string_from_stream};
use std::io::{Read, Write};

#[derive(Debug, PartialEq)]
pub struct Unsubscribe {
    pub payload: Vec<UnsubscribeTopic>,
}

#[derive(Debug, PartialEq)]
pub struct UnsubscribeTopic {
    pub topic_filter: String,
}

impl Unsubscribe {
    pub fn write_to(&self, stream: &mut dyn Write) -> std::io::Result<()> {
        self.write_fixed_header(stream)?;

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

        let fixed_header= FixedHeader{
            packet_type: UNSUBSCRIBE_PACKET_TYPE,
            flags: 0,
            remaining_length: remaining_length as u32,
        };
        fixed_header.write_to(stream)?;
        Ok(())
    }

    pub fn read_from(stream: &mut dyn Read, fixedHeader: &FixedHeader) -> std::io::Result<Unsubscribe> {
        let mut payload: Vec<UnsubscribeTopic> = Vec::new();
        payload.push(UnsubscribeTopic::read_from(stream).unwrap());
        Ok(Unsubscribe { payload })
    }
}

impl UnsubscribeTopic {
    pub fn write_to(&self, stream: &mut dyn Write) -> std::io::Result<()> {
        let msb = (0 as u8).to_be_bytes(); // Length MSB (0)
        let lsb = (self.topic_filter.as_bytes().len() as u8).to_be_bytes(); // Length LSB (3)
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
}

#[cfg(test)]
mod tests {

    use std::io::Cursor;
    use crate::fixed_header::FixedHeader;
    use crate::publish::Publish;
    use crate::unsubscribe::{Unsubscribe, UnsubscribeTopic};

    #[test]
    fn parse() {
        let mut stream = &mut Cursor::new(Vec::new());

        // Given
        let fixedHeader = FixedHeader {
            packet_type: 0,
            flags: 0,
            remaining_length: 100
        };

        let unsubscribeTopic = UnsubscribeTopic {
            topic_filter: "TOPIC_NAME".to_string()
        };

        let mut payload = Vec::new();
        payload.push(unsubscribeTopic);

        let packet = Unsubscribe {
            payload: payload
        };

        // When
        packet.write_to(&mut stream).ok();
        stream.set_position(0);
        FixedHeader::read_from(stream).ok();
        let result = Unsubscribe::read_from(stream, &fixedHeader).unwrap();

        // Then
        assert_eq!(packet.payload, result.payload);
    }
}
