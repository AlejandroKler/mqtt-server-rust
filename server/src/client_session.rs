use std::net::TcpStream;

#[derive(Debug)]
pub struct ClientSession {
    pub tcp_stream: TcpStream,
    pub connected: bool, // If already receive a CONNECT packet
    pub subscriptions: Vec<Subscription>,
}

impl ClientSession {
    pub fn disconnect(&self) {
        // TODO
    }
}

#[derive(Debug)]
pub struct Subscription {
    pub topic: String,
    pub qos: u8,
}