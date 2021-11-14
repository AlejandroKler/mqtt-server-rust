use std::net::TcpStream;

pub struct ServerSession<'a> {
    pub tcp_stream: &'a mut TcpStream,
}

