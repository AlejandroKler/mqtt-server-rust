use std::net::TcpStream;

pub struct ClientSession<'a> {
    pub tcp_stream: &'a mut TcpStream,
    pub connected: bool, // If already receive a CONNECT packet
}

impl ClientSession<'_> {
    pub fn disconnect(&self) {
        // TODO
    }
}