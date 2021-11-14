use std::io::{Read, Write};

#[derive(Debug)]
pub struct Connack {
    pub session_present: bool,
    pub return_code: u8,
}

impl Connack {

    pub fn read_from(stream: &mut dyn Read) -> std::io::Result<Connack> {
        let mut buffer = [0u8];
        stream.read_exact(&mut buffer)?;
        let byte1 = u8::from_be_bytes(buffer);
        let session_present = (byte1 << 7) >> 7 == 1u8;

        let mut buffer = [0u8];
        stream.read_exact(&mut buffer)?;
        let return_code = u8::from_be_bytes(buffer);

        return Ok(Connack{
            session_present,
            return_code
        });
    }

    pub fn write_to(&self, stream: &mut dyn Write) -> std::io::Result<()> {
        let byte0 = self.ok.to_be_bytes();
        stream.write(&byte0).ok();

        Ok(())
    }
}