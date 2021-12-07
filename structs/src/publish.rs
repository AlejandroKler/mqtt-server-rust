use std::io::{Read, Write};
use crate::fixed_header::FixedHeader;
use crate::packet_type::PUBLISH_PACKET_TYPE;
use crate::utils::read_string_from_stream;

#[derive(Debug)]
pub struct Publish {
    pub dup_flag: bool,
    pub qos: u8,
    pub retain_flag: bool,
    pub topic_name: String,
    pub payload: Vec<u8>,
}

impl Publish {
    pub fn write_to(&self, stream: &mut dyn Write) -> std::io::Result<()> {
        self.write_fixed_header(stream)?;

        let mut buf_vector : Vec<&[u8]> = Vec::new();
        let msb = (0 as u8).to_be_bytes(); // Length MSB (0)
        let lsb = (self.topic_name.as_bytes().len() as u8).to_be_bytes(); // Length LSB (3)
        let topic = self.topic_name.as_bytes();
        let qos = (self.qos as u8).to_be_bytes();
        let msb_packet_identifier = (0 as u8).to_be_bytes(); // Length MSB (0)
        let lsb_packet_identifier = (10 as u8).to_be_bytes(); // Length LSB (3)

        buf_vector.push(&msb);
        buf_vector.push(&lsb);
        buf_vector.push(topic);
        buf_vector.push(&qos);
        buf_vector.push(&msb_packet_identifier);
        buf_vector.push(&lsb_packet_identifier);
        buf_vector.push(&self.payload);

        for item in buf_vector {
            stream.write(item)?;
        }

        Ok(())
    }

    fn write_fixed_header(&self, stream: &mut dyn Write) -> std::io::Result<()> {
        let mut remaining_length = 2; // Variable header
        remaining_length = remaining_length + self.topic_name.len() + self.payload.len() + 5;

        let fixed_header= FixedHeader{
            packet_type: PUBLISH_PACKET_TYPE,
            flags: 0,
            remaining_length: remaining_length as u32,
        };
        fixed_header.write_to(stream)?;
        Ok(())
    }

    pub fn read_from(stream: &mut dyn Read, fixed_header: &FixedHeader) -> std::io::Result<Publish> {
        let mut buffer = [0u8];
        stream.read_exact(&mut buffer)?;
        stream.read_exact(&mut buffer)?;
        let topic_length = u8::from_be_bytes(buffer);

        // Leo nombre del tópico
        let topic = read_string_from_stream(stream, topic_length);

        stream.read_exact(&mut buffer)?;
        let qos = u8::from_be_bytes(buffer);

        stream.read_exact(&mut buffer)?;
        stream.read_exact(&mut buffer)?;

        let payload_length = fixed_header.remaining_length - topic_length as u32 - 5;

        let mut payload_buf = vec![0; payload_length.try_into().unwrap()];
        //stream.read_exact(&mut payload_buf)?;
        stream.read_to_end(&mut payload_buf)?;
        let payload = payload_buf.clone();

        Ok(Publish {
            dup_flag: true,
            qos: qos,
            retain_flag: false,
            topic_name: topic,
            payload: payload
        })
    }
}

#[cfg(test)]
mod tests {

    use std::io::Cursor;
    use crate::fixed_header::FixedHeader;
    use crate::publish::Publish;

    #[test]
    fn parse() {
        let mut stream = &mut Cursor::new(Vec::new()); // Create fake stream

        // Given
        let fixed_header = FixedHeader {
            packet_type: 0,
            flags: 0,
            remaining_length: 9
        };

        let packet = Publish {
            dup_flag: true,
            qos: 1,
            retain_flag: false,
            topic_name: "test".to_string(),
            payload: vec![1]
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
    }
}