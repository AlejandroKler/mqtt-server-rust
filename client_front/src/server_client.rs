use std::net::TcpStream;
use std::sync::mpsc::{Sender, Receiver, channel};
use structs::publish::Publish;

pub struct ServerSession {
    pub tcp_stream: TcpStream,
    pub publish_sender: Sender<Publish>,
    pub publish_receiver: Receiver<Publish>
}
