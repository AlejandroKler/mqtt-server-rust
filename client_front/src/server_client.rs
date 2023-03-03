use std::net::TcpStream;
use std::sync::mpsc::{Sender, Receiver};
use structs::puback::Puback;
use structs::publish::Publish;

pub struct ServerSession {
    pub tcp_stream: TcpStream,
    pub publish_sender: Sender<Publish>,
    pub publish_receiver: Receiver<Publish>,
    pub puback_sender: Sender<Puback>,
    pub puback_receiver: Receiver<Puback>
}
