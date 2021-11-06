use std::io::{Write};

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
    pub fn write_to(&self, stream: &mut dyn Write) -> std::io::Result<()> {

        let byte0 = (0 as u8).to_be_bytes(); // Length MSB (0)
        let byte1 = (4 as u8).to_be_bytes(); // Length LSB (4)

        stream.write(&byte0)?;
        stream.write(&byte1)?;

        stream.write(&self.protocol.as_bytes())?;

        let byte7 = (4 as u8).to_be_bytes(); // level
        stream.write(&byte7)?;

        let mut byte8 :u8 = 0;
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
        if self.will_flag {
            byte8 = byte8 | (4 as u8);
        }
        if self.clean_session {
            byte8 = byte8 | (2 as u8);
        }
        stream.write(&[byte8])?;

        /*let size_be = (self.protocol.len() as u32).to_be_bytes();
        stream.write(&size_be)?;
        stream.write(&self.protocol.as_bytes())?;*/
        Ok(())
    }
}