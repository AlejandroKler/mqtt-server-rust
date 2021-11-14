use std::io::{Read, Write};

#[derive(Debug)]
pub struct Connack {
    pub session_present: bool,
    pub return_code: u8,
}

impl Connack {

    pub fn read_from(stream: &mut dyn Read) -> std::io::Result<Connack> {

        // Session present
        let mut buffer = [0u8];
        stream.read_exact(&mut buffer)?;
        let byte1 = u8::from_be_bytes(buffer);
        let session_present = (byte1 << 7) >> 7 == 1u8;

        // Return code
        let mut buffer = [0u8];
        stream.read_exact(&mut buffer)?;
        let return_code = u8::from_be_bytes(buffer);

        return Ok(Connack{
            session_present,
            return_code
        });
    }

    pub fn write_to(&self, stream: &mut dyn Write) -> std::io::Result<()> {

        // Session present
        let mut byte0 = 0u8;
        if self.session_present {
            byte0 = 1u8;
        }
        stream.write(&byte0.to_be_bytes()).ok();

        // Return code
        stream.write(&self.return_code.to_be_bytes()).ok();

        Ok(())
    }
}

#[cfg(test)]
mod tests {

    use crate::connack::Connack;
    use std::io::Cursor;

    #[test]
    fn parse() {
        let mut stream = &mut Cursor::new(Vec::new()); // Create fake stream

        // Given
        let packet = Connack {
            session_present: true,
            return_code: 18u8
        };

        // When
        packet.write_to(&mut stream).ok();
        stream.set_position(0); // Restart cursor position in stream
        let result = Connack::read_from(stream).unwrap();

        // Then
        assert_eq!(packet.session_present, result.session_present);
        assert_eq!(packet.return_code, result.return_code);
    }
}
