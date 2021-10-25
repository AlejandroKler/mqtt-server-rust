use std::io::{Read};

#[derive(Debug)]
pub struct Connect<> {
    pub protocol: String,
}

impl Connect {
    pub fn read_from(stream: &mut dyn Read) -> std::io::Result<Connect> {
        let mut num_buffer = [0u8; 4];

        stream.read_exact(&mut num_buffer)?;
        let size = u32::from_be_bytes(num_buffer);
        let mut protocol_buf = vec![0; size as usize];
        stream.read_exact(&mut protocol_buf)?;
        let protocol_str = std::str::from_utf8(&protocol_buf).expect("Error al leer el protocolo");
        let protocol = protocol_str.to_owned();
        let connect = Connect{protocol};
        Ok(connect)
    }
}