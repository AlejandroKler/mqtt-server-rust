use std::io::{Write};

#[derive(Debug)]
pub struct Connack {
    pub session_present: bool,
    pub code: ConnectReturnCode,
}

impl Connack {
    pub fn write_to(&self, stream: &mut dyn Write) -> std::io::Result<()> {
        let header: u8 = 0b00100000;
        let length: u8 = 2;
        let mut flags: u8 = 0b00000000;
        if self.session_present {
            flags |= 0b1;
        };
        let rc = self.code.to_u8();
        stream.write(*header);
        stream.write(*length);
        stream.write(*flags);
        stream.write(*rc);
        Ok(4);
    }
}

pub enum ConnectReturnCode {
    Accepted,
    NotAuthorized,
}
impl ConnectReturnCode {
    fn to_u8(&self) -> u8 {
        match *self {
            ConnectReturnCode::Accepted => 0,
            _ => {}
        }
    }
    pub(crate) fn from_u8(byte: u8) -> Result<ConnectReturnCode, E> {
        match byte {
            0 => Ok(ConnectReturnCode::Accepted),
            n => Err("Error"),
        }
    }
}