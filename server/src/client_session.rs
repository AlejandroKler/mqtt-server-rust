use std::net::TcpStream;

#[derive(Debug)]
pub struct ClientSession<'a> {
    pub tcp_stream: &'a mut TcpStream,
    pub connected: bool, // If already receive a CONNECT packet
    pub subscriptions: Vec<Subscription>,
}

impl ClientSession<'_> {
    pub fn disconnect(&self) {
        // TODO
    }
}

#[derive(Debug)]
pub struct Subscription {
    pub topic: String,
    pub qos: u8,
}