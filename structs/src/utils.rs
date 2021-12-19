use std::io::{Read, Write};

/// Read from stream size bytes and return the content string

pub fn read_string_from_stream(stream: &mut dyn Read, size: u8) -> String {
    let mut str_buf = vec![0; size as usize];
    stream
        .read_exact(&mut str_buf)
        .expect("Error al leer el protocolo");
    let str = std::str::from_utf8(&str_buf).expect("Error al leer el protocolo");
    return str.to_string();
}

/// Write a string to the stream

pub fn write_encoded_string(stream: &mut dyn Write, text: &String) {
    let len = (text.len() as u16).to_be_bytes();
    stream.write(&len).ok();
    stream.write(&text.as_bytes()).ok();
}

pub fn read_encoded_string(stream: &mut dyn Read) -> String {
    let mut buffer = [0u8; 2];
    stream.read_exact(&mut buffer).ok();
    let len = u16::from_be_bytes(buffer);
    let mut text_buf = vec![0; len as usize];
    stream.read_exact(&mut text_buf).ok();
    return std::str::from_utf8(&text_buf)
        .expect("Error reading encoded string")
        .to_owned();
}

pub fn write_encoded_bytes(stream: &mut dyn Write, vec: &Vec<u8>) {
    let len = vec.len() as u16;
    stream.write(&len.to_be_bytes()).ok();
    stream.write(&vec).ok();
}

pub fn read_encoded_bytes(stream: &mut dyn Read) -> Vec<u8> {
    let mut buffer = [0u8; 2];
    stream.read_exact(&mut buffer).ok();
    let len = u16::from_be_bytes(buffer);
    let mut vec = vec![0; len as usize];
    stream.read_exact(&mut vec).ok();
    return vec;
}

/*pub fn get_remaining_length(buf_vector: &Vec<&[u8]>) -> u8 {
    return buf_vector.iter().map(|&v| v.len() as u8).sum()
}*/
