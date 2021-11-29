use std::io::{Read,Write};

#[derive(Debug)]
pub struct Puback {}

impl Puback {
    pub fn write_to(&self, _stream: &mut dyn Write) -> std::io::Result<()> {
        Ok(())
    }

    pub fn read_from(_stream: &mut dyn Read) -> std::io::Result<Puback> {
        Ok(Puback {})
    }
}