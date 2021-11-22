use crate::{fixed_header::FixedHeader, packet_type::SUBSCRIBE_PACKET_TYPE, utils::read_string_from_stream};
use std::io::{Read, Write};

#[derive(Debug)]
pub struct Subscribe {
    pub payload: Vec<SubscribeTopic>,
}

#[derive(Debug)]
pub struct SubscribeTopic {
    pub topic_filter: String,
    pub qos: u8,
}

impl Subscribe {
    pub fn write_to(&self, stream: &mut dyn Write) -> std::io::Result<()> {
        self.write_fixed_header(stream)?;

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
            remaining_length += 3 + subscribe_topic.topic_filter.len();
        }

        let fixed_header= FixedHeader{
            packet_type: SUBSCRIBE_PACKET_TYPE,
            flags: 0,
            remaining_length: remaining_length as u32,
        };
        fixed_header.write_to(stream)?;
        Ok(())
    }

    pub fn read_from(stream: &mut dyn Read) -> std::io::Result<Subscribe> {
        let mut payload: Vec<SubscribeTopic> = Vec::new();
        payload.push(SubscribeTopic::read_from(stream).unwrap());
        Ok(Subscribe { payload })
    }
}

impl SubscribeTopic {
    pub fn write_to(&self, stream: &mut dyn Write) -> std::io::Result<()> {
        let msb = (0 as u8).to_be_bytes(); // Length MSB (0)
        let lsb = (self.topic_filter.as_bytes().len() as u8).to_be_bytes(); // Length LSB (3)

        stream.write(&msb)?;
        stream.write(&lsb)?;

        stream.write(&self.topic_filter.as_bytes())?;

        let qos = (self.qos as u8).to_be_bytes();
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
}

pub struct Suback {
    pub code: Vec<u8>,
}

impl Suback {
    pub fn write_to(&self, stream: &mut dyn Write) -> std::io::Result<()> {
        for codes in &self.code {
            stream
                .write(&codes.to_be_bytes())
                .expect("Error al leer el protocolo");
            return Ok(());
        }
        Ok(())
    }
}
