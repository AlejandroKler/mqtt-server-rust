use std::io::{Read};
use crate::utils::read_str;

#[derive(Debug)]
pub struct Connect<'a> {
    pub keep_alive: u16,
    pub client_id: &'a str,
    pub clean_session: bool,
    pub last_will: Option<LastWill<'a>>,
    pub username: Option<&'a str>,
    pub password: Option<&'a [u8]>,
}

#[derive(Debug)]
pub enum QoS {
    AtMostOnce,
    AtLeastOnce
}

#[derive(Debug, PartialEq)]
impl QoS {
    pub fn to_u8(&self) -> u8 {
        match *self {
            QoS::AtMostOnce => 0,
            QoS::AtLeastOnce => 1,
        }
    }

    pub(crate) fn from_u8(byte: u8) -> Result<QoS, Err> {
        match byte {
            0 => Ok(QoS::AtMostOnce),
            1 => Ok(QoS::AtLeastOnce),
            n => Err("Error in QoS"),
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct LastWill<'a> {
    pub topic: &'a str,
    pub message: &'a u8,
    pub qos: QoS,
    pub retain: bool,
}

impl Connect {
    pub fn read_from(stream: &mut dyn Read, buf: &mut [u8]) -> Result<Self, Err> {
        let mut byte_buffer = [0u8; 4];

        // 1 byte
        stream.read_exact(&mut byte_buffer);
        let connect_flags = u8::from_be_bytes(byte_buffer);

        // 2 bytes
        stream.read_exact(&mut byte_buffer);
        let keep_alive = u16::from_be_bytes(byte_buffer);

        let client_id = read_str(buf, stream)?;

        let last_will = if connect_flags & 0b100 != 0 {
            let will_topic = read_str(stream, buf)?;
            stream.read_exact(buf)?;
            let will_message = u8::from_be_bytes(byte_buffer);
            let will_qod = QoS::from_u8((connect_flags & 0b11000) >> 3)?;
            Some(LastWill {
                topic: will_topic,
                message: *will_message,
                qos: will_qod,
                retain: (connect_flags & 0b00100000) != 0,
            })
        } else {
            None
        };

        let username = if connect_flags & 0b10000000 != 0 {
            Some(read_str(buf, stream)?)
        } else {
            None
        };

        let password = if connect_flags & 0b01000000 != 0 {
            stream.read_exact(buf)?;
            let will_message = u8::from_be_bytes(byte_buffer);
            Some(read_bytes(buf, stream)?)
        } else {
            None
        };

        let clean_session = (connect_flags & 0b10) != 0;

        Ok(Connect {
            keep_alive,
            client_id,
            username,
            password,
            last_will,
            clean_session,
        })
    }
}