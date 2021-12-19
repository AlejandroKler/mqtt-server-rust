use std::net::TcpStream;

/// Contains client's data

#[derive(Debug)]
pub struct ClientSession {
    pub client_id: String,
    pub tcp_stream: TcpStream,
    pub connected: bool,     // if stream is connected
    pub clean_session: bool, // received in CONNECT packet
    pub subscriptions: Vec<Subscription>,
    pub keep_alive: u16,
    pub will_retain: bool,
    pub will_topic: Option<String>,
    pub will_message: Option<Vec<u8>>,
    pub will_qos: u8,
}

impl ClientSession {
    pub fn create(tcp_stream: TcpStream, client_id: String) -> ClientSession {
        ClientSession {
            client_id,
            tcp_stream,
            connected: true,
            clean_session: false,
            subscriptions: Vec::new(),
            keep_alive: 0,
            will_retain: false,
            will_topic: None,
            will_message: None,
            will_qos: 0,
        }
    }

    /// Restores client session data keeping older client session subscriptions
    pub fn restore_session(
        other_client_session: &ClientSession,
        tcp_stream: TcpStream,
        client_id: String,
    ) -> ClientSession {
        let mut new = ClientSession::create(tcp_stream, client_id);
        for subscription in &other_client_session.subscriptions {
            new.subscriptions.push(Subscription {
                topic: subscription.topic.to_owned(),
                qos: subscription.qos,
            });
        }
        //other_client_session.disconnect();
        new
    }
}

/// Contains client's topic's subscriptions

#[derive(Debug)]
pub struct Subscription {
    pub topic: String,
    pub qos: u8,
}
