use std::io::{Write};

#[derive(Debug)]
pub struct Connect<> {
    pub protocol: String,
}

impl Connect {
    pub fn write_to(&self, stream: &mut dyn Write) -> std::io::Result<()> {
        let size_be = (self.protocol.len() as u32).to_be_bytes();
        stream.write(&size_be)?;
        stream.write(&self.protocol.as_bytes())?;
        Ok(())
    }
}