use std::io;
use std::io::{Cursor, Read, Write};
use std::net::TcpStream;

#[derive(Debug)]
pub struct StreamWrapper {
    tcp_stream: Option<TcpStream>,
    cursor: Option<Cursor<Vec<u8>>>,
}

impl StreamWrapper {
    pub fn new(tcp_stream: TcpStream) -> Self {
        Self {
            tcp_stream: Some(tcp_stream),
            cursor: None,
        }
    }

    pub fn empty() -> Self {
        Self {
            tcp_stream: None,
            cursor: None,
        }
    }

    /// Only for tests
    pub fn new_with_cursor(cursor: Cursor<Vec<u8>>) -> Self {
        Self {
            tcp_stream: None,
            cursor: Some(cursor),
        }
    }

    pub fn read(&mut self) -> &mut dyn Read {
        if let Some(tcp_stream) = &mut self.tcp_stream {
            tcp_stream
        } else {
            self.cursor.as_mut().unwrap()
        }
    }

    pub fn write(&mut self) -> &mut dyn Write {
        if let Some(tcp_stream) = &mut self.tcp_stream {
            tcp_stream
        } else {
            self.cursor.as_mut().unwrap()
        }
    }

    pub fn set_position(&mut self, position: u64) {
        if let Some(cursor) = &mut self.cursor {
            cursor.set_position(position);
        }
    }

    pub fn shutdown(&self) -> io::Result<()> {
        if let Some(tcp_stream) = &self.tcp_stream {
            return tcp_stream.shutdown(std::net::Shutdown::Both);
        }
        Err(io::Error::new(
            io::ErrorKind::Other,
            "Should have a tcp stream",
        ))
    }

    pub fn set_read_timeout(&self, duration: Option<std::time::Duration>) -> io::Result<()> {
        if let Some(tcp_stream) = &self.tcp_stream {
            return tcp_stream.set_read_timeout(duration);
        }
        Err(io::Error::new(
            io::ErrorKind::Other,
            "Should have a tcp stream",
        ))
    }

    pub fn peek(&self, buf: &mut [u8]) -> io::Result<usize> {
        if let Some(tcp_stream) = &self.tcp_stream {
            return tcp_stream.peek(buf);
        }
        Err(io::Error::new(
            io::ErrorKind::Other,
            "Should have a tcp stream",
        ))
    }
}
