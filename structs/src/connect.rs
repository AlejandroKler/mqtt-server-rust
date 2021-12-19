use crate::{
    fixed_header::FixedHeader,
    packet_type::CONNECT_PACKET_TYPE,
    utils::{read_encoded_bytes, read_encoded_string, write_encoded_bytes, write_encoded_string},
};
use std::io::{Read, Write};

#[derive(Debug)]
pub struct Connect {
    pub protocol: String,
    pub protocol_level: u8,
    pub username: Option<String>,
    pub password: Option<Vec<u8>>,
    pub clean_session: bool,
    pub keep_alive: u16,
    pub client_id: String,
    pub will_retain: bool,
    pub will_topic: Option<String>,
    pub will_message: Option<Vec<u8>>,
    pub qos: u8,
}

impl Connect {
    pub fn write_to(&self, stream: &mut dyn Write) -> std::io::Result<()> {
        self.write_fixed_header(stream)?;

        let byte0 = (0 as u8).to_be_bytes(); // Length MSB (0)
        let byte1 = (4 as u8).to_be_bytes(); // Length LSB (4)

        stream.write(&byte0)?;
        stream.write(&byte1)?;

        stream.write(&self.protocol.as_bytes())?;

        let byte7 = (4 as u8).to_be_bytes(); // level
        stream.write(&byte7)?;

        let mut byte8: u8 = 0;
        if self.username.is_some() {
            byte8 = byte8 | (128 as u8);
        }
        if self.password.is_some() {
            byte8 = byte8 | (64 as u8);
        }
        if self.will_retain {
            byte8 = byte8 | (32 as u8);
        }
        byte8 = byte8 | (&self.qos << 3);
        if self.will_message.is_some() {
            byte8 = byte8 | (4 as u8);
        }
        if self.clean_session {
            byte8 = byte8 | (2 as u8);
        }
        stream.write(&[byte8])?;

        // Keep alive
        let keep_alive_bytes = self.keep_alive.to_be_bytes();
        stream.write(&keep_alive_bytes)?;

        // Payload

        // Client id
        write_encoded_string(stream, &self.client_id);

        // Will Topic
        if self.will_topic.is_some() {
            write_encoded_string(stream, &self.will_topic.as_ref().unwrap());
        }

        // Will Message
        if self.will_message.is_some() {
            write_encoded_bytes(stream, &self.will_message.as_ref().unwrap());
        }

        // Username
        if self.username.is_some() {
            write_encoded_string(stream, &self.username.as_ref().unwrap());
        }

        // Password
        if self.password.is_some() {
            write_encoded_bytes(stream, &self.password.as_ref().unwrap());
        }

        Ok(())
    }

    fn write_fixed_header(&self, stream: &mut dyn Write) -> std::io::Result<()> {
        let mut remaining_length = 10; // Variable header
        remaining_length += 2 + self.client_id.len();
        if self.will_topic.is_some() {
            remaining_length += 2 + self.will_topic.as_ref().unwrap().len();
        }
        if self.will_message.is_some() {
            remaining_length += 2 + self.will_message.as_ref().unwrap().len();
        }
        if self.username.is_some() {
            remaining_length += 2 + self.username.as_ref().unwrap().len();
        }
        if self.password.is_some() {
            remaining_length += 2 + self.password.as_ref().unwrap().len();
        }

        let fixed_header = FixedHeader {
            packet_type: CONNECT_PACKET_TYPE,
            flags: 0,
            remaining_length: remaining_length as u32,
        };
        fixed_header.write_to(stream)?;
        Ok(())
    }

    pub fn read_from(
        stream: &mut dyn Read,
        _fixed_header: &FixedHeader,
    ) -> std::io::Result<Connect> {
        let mut buffer = [0u8];
        stream.read_exact(&mut buffer)?;
        stream.read_exact(&mut buffer)?;

        let mut protocol_buf = vec![0; 4 as usize];
        stream.read_exact(&mut protocol_buf)?;
        let protocol_str = std::str::from_utf8(&protocol_buf).expect("Error al leer el protocolo");
        let protocol = protocol_str.to_owned();

        stream.read_exact(&mut buffer)?;
        let protocol_level = u8::from_be_bytes(buffer);

        let mut buffer = [0u8];
        stream.read_exact(&mut buffer)?;
        let byte8 = u8::from_be_bytes(buffer);

        let clean_session = byte8 & (1 << 1) != 0;
        let will_flag = byte8 & (1 << 2) != 0;
        let will_retain = byte8 & (1 << 5) != 0;
        let password_flag = byte8 & (1 << 6) != 0;
        let username_flag = byte8 & (1 << 7) != 0;
        let qos: u8 = (byte8 << 3) >> 6;

        // Keep alive
        let mut buffer = [0u8; 2];
        stream.read_exact(&mut buffer)?;
        let keep_alive = u16::from_be_bytes(buffer);

        // Payload

        let client_id = read_encoded_string(stream);

        let mut will_topic = None;
        let mut will_message = None;
        if will_flag {
            will_topic = Some(read_encoded_string(stream));
            will_message = Some(read_encoded_bytes(stream));
        }

        let mut username = None;
        if username_flag {
            username = Some(read_encoded_string(stream));
        }

        let mut password = None;
        if password_flag {
            password = Some(read_encoded_bytes(stream));
        }

        let connect = Connect {
            protocol,
            protocol_level,
            username,
            password,
            will_retain,
            qos,
            clean_session,
            keep_alive,
            client_id,
            will_topic,
            will_message,
        };
        Ok(connect)
    }
}

#[cfg(test)]
mod tests {

    use crate::{connect::Connect, fixed_header::FixedHeader, packet_type::CONNECT_PACKET_TYPE};
    use std::io::Cursor;

    #[test]
    fn parse() {
        let mut stream = &mut Cursor::new(Vec::new()); // Create fake stream

        // Given
        let packet = Connect {
            protocol: "MQTT".to_owned(),
            protocol_level: 4,
            username: Some("user_name".to_owned()),
            password: Some([4u8, 3u8, 2u8, 1u8].to_vec()),
            will_retain: true,
            qos: 1,
            clean_session: true,
            keep_alive: 120,
            client_id: "client-12314".to_owned(),
            will_topic: Some("will-topic".to_owned()),
            will_message: Some([12u8, 14u8].to_vec()),
        };
        let fixed_header = FixedHeader {
            packet_type: CONNECT_PACKET_TYPE,
            flags: 0,
            remaining_length: 100,
        };

        // When
        packet.write_to(&mut stream).ok();
        stream.set_position(0); // Restart cursor position in stream
        FixedHeader::read_from(stream).ok();
        let result = Connect::read_from(stream, &fixed_header).unwrap();

        // Then
        assert_eq!(packet.protocol, result.protocol);
        assert_eq!(packet.protocol_level, result.protocol_level);
        assert_eq!(packet.username, result.username);
        assert_eq!(packet.password, result.password);
        assert_eq!(packet.will_retain, result.will_retain);
        assert_eq!(packet.qos, result.qos);
        assert_eq!(packet.clean_session, result.clean_session);
        assert_eq!(packet.keep_alive, result.keep_alive);
        assert_eq!(packet.client_id, result.client_id);
        assert_eq!(packet.will_topic, result.will_topic);
        assert_eq!(packet.will_message, result.will_message);
    }
}
