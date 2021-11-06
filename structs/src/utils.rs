use std::io::Read;

pub fn read_string_from_stream(stream: &mut dyn Read, size: u8) -> String {
    let mut str_buf = vec![0; size as usize];
    stream.read_exact(&mut str_buf).expect("Error al leer el protocolo");
    let str = std::str::from_utf8(&str_buf).expect("Error al leer el protocolo");
    return str.to_string();
}