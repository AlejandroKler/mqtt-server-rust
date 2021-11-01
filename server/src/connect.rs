use std::io::{Read, Write};
use crate::utils::read_str;


#[derive(Debug, Clone, PartialEq)]
pub struct Connect {
    pub keep_alive: u16,
    pub client_id: str,
    pub clean_session: bool,
    pub last_will: Option<LastWill>,
    pub username: Option<str>,
    pub password: Option<[u8]>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "derive", derive(Serialize, Deserialize))]
pub enum QoS {
    AtMostOnce,
    AtLeastOnce
}

impl QoS {
    pub(crate) fn to_u8(&self) -> u8 {
        match *self {
            QoS::AtMostOnce => 0,
            QoS::AtLeastOnce => 1,
        }
    }

    pub(crate) fn from_u8(byte: u8) -> Result<QoS, E> {
        match byte {
            0 => Ok(QoS::AtMostOnce),
            1 => Ok(QoS::AtLeastOnce),
            n => Err(Error::InvalidQos(n)),
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct LastWill {
    pub topic: str,
    pub message: [u8],
    pub qos: QoS,
    pub retain: bool,
}

impl Connect {
    pub fn read_from(stream: &mut dyn Read, buf: &mut [u8]) -> Result<Self, E> {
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
            let will_message = read_bytes(buf, stream)?;
            let will_qod = QoS::from_u8((connect_flags & 0b11000) >> 3)?;
            Some(LastWill {
                topic: will_topic,
                message: will_message,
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