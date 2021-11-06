use std::io::{Read};

#[derive(Debug)]
pub struct Connect<> {
    pub protocol: String,
    pub username: Option<String>,
    pub password: Option<String>,
    pub will_retain: bool,
    pub qos: u8,
    pub will_flag: bool,
    pub clean_session: bool,
}

impl Connect {
    pub fn read_from(stream: &mut dyn Read) -> std::io::Result<Connect> {

        let mut buffer = [0u8];
        stream.read_exact(&mut buffer)?;
        stream.read_exact(&mut buffer)?;

        let mut protocol_buf = vec![0; 4 as usize];
        stream.read_exact(&mut protocol_buf)?;
        let protocol_str = std::str::from_utf8(&protocol_buf).expect("Error al leer el protocolo");
        let protocol = protocol_str.to_owned();

        stream.read_exact(&mut buffer)?;
        let level = u8::from_be_bytes(buffer);
        if level != 4 {
            // TODO close connection
        }

        let mut buffer = [0u8];
        stream.read_exact(&mut buffer)?;
        let byte8 = u8::from_be_bytes(buffer);

        let clean_session =  byte8 & (1 << 1) != 0;
        let will_flag =  byte8 & (1 << 2) != 0;
        let will_retain =  byte8 & (1 << 5) != 0;
        let password_flag =  byte8 & (1 << 6) != 0;
        let username_flag =  byte8 & (1 << 7) != 0;

        let username = if username_flag { Some("con user".to_owned()) } else { None };
        let password = if password_flag { Some("con pass".to_owned()) } else { None };

        let qos: u8 = (byte8 << 3) >> 6;

        let connect = Connect{
            protocol,
            username,
            password,
            will_retain,
            qos,
            will_flag,
            clean_session,
        };
        Ok(connect)
    }
}