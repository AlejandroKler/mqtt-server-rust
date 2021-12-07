use std::{net::TcpStream, sync::{Arc, Mutex}};

#[derive(Debug)]
pub struct ClientSession {
    pub tcp_stream: TcpStream,
    pub connected: bool, // If already receive a CONNECT packet
    pub subscriptions: Vec<Subscription>,
}

impl ClientSession {

    pub fn create(tcp_stream: TcpStream) -> ClientSession {
        ClientSession{
            tcp_stream,
            connected: false,
            subscriptions: Vec::new(),
        }
    }

    pub fn restore_session(arc_other_client_session: Arc<Mutex<ClientSession>>, tcp_stream: TcpStream) -> ClientSession {
        let other_client_session = arc_other_client_session.as_ref().lock().ok().unwrap();
        let mut new = ClientSession::create(tcp_stream);
        for subscription in &other_client_session.subscriptions {
            new.subscriptions.push(Subscription { topic: subscription.topic.to_owned(), qos: subscription.qos });   
        }
        //other_client_session.disconnect();
        new
    }
}

#[derive(Debug)]
pub struct Subscription {
    pub topic: String,
    pub qos: u8,
}