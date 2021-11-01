use std::io::Read;

pub fn read_str<'a>(stream: &mut dyn Read, byte_buffer: &mut [u8]) -> Result<&'a str, E> {
    stream.read_exact(byte_buffer)?;
    let buffer_str = std::str::from_utf8(&byte_buffer).expect("Error al leer el protocolo");
    let str = buffer_str.to_owned();
    Ok(&str)
}