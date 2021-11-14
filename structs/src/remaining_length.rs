use std::io::Error;
use std::io::ErrorKind;
use std::io::Read;
use std::io::Result;
use std::io::Write;

pub fn from_bytes_to_size(stream: &mut dyn Read) -> Result<u32> {
    let mut multiplier: u32 = 1;
    let mut value: u32 = 0;
    let mut encoded_byte: u8;
    loop {
        let mut byte_buffer = [0u8; 1];
        stream.read_exact(&mut byte_buffer)?;
        encoded_byte = u8::from_be_bytes(byte_buffer);

        value += ((encoded_byte & 127) as u32) * multiplier;

        if u32::from(multiplier) > 128_u32 * 128_u32 * 128_u32 {
            return Err(Error::new(ErrorKind::Other, "Malformed Remaining Length"));
        }

        multiplier *= 128;

        if encoded_byte & 128 == 0 {
            break;
        }
    }
    return Ok(value);
}

pub fn write_size_in_stream(stream: &mut dyn Write, size: &u32) {
    let mut number = *size;
    let mut encoded_byte: u8;
    loop {
        encoded_byte = (number % 128) as u8;
        number = number / 128;

        if number > 0 {
            encoded_byte = encoded_byte | 128;
        }

        stream
            .write(&[encoded_byte])
            .expect("Fail writing bytes for remaining length");

        if number <= 0 {
            break;
        }
    }
}

#[cfg(test)]
mod tests {

    use crate::remaining_length::from_bytes_to_size;
    use crate::remaining_length::write_size_in_stream;
    use std::io::Cursor;

    #[test]
    fn test() {
        util_test_with_size(1);
        util_test_with_size(77);
        util_test_with_size(321);
        util_test_with_size(12450);
        util_test_with_size(16384);
        util_test_with_size(2097152);
    }

    fn util_test_with_size(size: u32) {
        // Create fake stream
        let mut stream = &mut Cursor::new(Vec::new());

        // Write remaining length
        write_size_in_stream(&mut stream, &size);

        // Restart cursor position in stream
        stream.set_position(0);

        // Read remaining length
        let remaining_len = from_bytes_to_size(&mut stream).unwrap();

        assert_eq!(remaining_len, size);
    }
}
