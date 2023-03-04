use crate::context::Context;
use crate::persisted_session::PersistedSession;
use crate::stream_wrapper::StreamWrapper;
use std::slice::Iter;
use std::sync::{Arc, Mutex};
use structs::connect::Connect;
use structs::subscribe::SubscribeTopic;

/// Contains client's data

#[derive(Debug)]
pub struct ClientSession {
    client_id: String,
    pub stream: StreamWrapper,
    pub connected: bool,
    clean_session: bool,
    subscriptions: Vec<SubscribeTopic>,
    keep_alive: u16,
    will_retain: bool,
    will_topic: Option<String>,
    will_message: Option<Vec<u8>>,
    will_qos: u8,
}

impl ClientSession {
    pub fn create_from_persisted_session(persisted_session: &PersistedSession) -> Self {
        let mut session = ClientSession {
            client_id: persisted_session.client_id.to_owned(),
            stream: StreamWrapper::empty(),
            connected: false,
            clean_session: persisted_session.clean_session,
            subscriptions: vec![],
            keep_alive: persisted_session.keep_alive,
            will_retain: persisted_session.will_retain,
            will_topic: persisted_session.will_topic.to_owned(),
            will_message: persisted_session.will_message.to_owned(),
            will_qos: persisted_session.will_qos,
        };
        for s in &persisted_session.subscriptions {
            session.subscriptions.push(SubscribeTopic {
                topic: s.topic.to_owned(),
                qos: s.qos,
            });
        }
        session
    }

    pub fn to_persisted_session(&self) -> PersistedSession {
        let mut session = PersistedSession {
            client_id: self.client_id.to_owned(),
            clean_session: self.clean_session,
            subscriptions: vec![],
            keep_alive: self.keep_alive,
            will_retain: self.will_retain,
            will_topic: self.will_topic.to_owned(),
            will_message: self.will_message.to_owned(),
            will_qos: self.will_qos,
        };
        for s in &self.subscriptions {
            session.subscriptions.push(SubscribeTopic {
                topic: s.topic.to_owned(),
                qos: s.qos,
            });
        }
        session
    }

    pub fn create(stream: StreamWrapper, client_id: String, connect: &Connect) -> Self {
        ClientSession {
            client_id,
            stream,
            connected: true,
            clean_session: false,
            subscriptions: Vec::new(),
            keep_alive: connect.keep_alive,
            will_retain: connect.will_retain,
            will_topic: connect.will_topic.clone(),
            will_message: connect.will_message.clone(),
            will_qos: connect.qos,
        }
    }

    /// Restores client session data keeping older client session subscriptions
    pub fn restore_session(
        other_client_session: &ClientSession,
        stream: StreamWrapper,
        client_id: String,
        connect: &Connect,
    ) -> ClientSession {
        let mut new = ClientSession::create(stream, client_id, connect);
        for subscription in &other_client_session.subscriptions {
            new.subscriptions.push(SubscribeTopic {
                topic: subscription.topic.to_owned(),
                qos: subscription.qos,
            });
        }
        //other_client_session.disconnect();
        new
    }

    pub fn client_id(&self) -> &str {
        &self.client_id
    }
    pub fn clean_session(&self) -> bool {
        self.clean_session
    }
    pub fn get_subscriptions(&self) -> Iter<'_, SubscribeTopic> {
        self.subscriptions.iter()
    }
    pub fn add_subscription(
        &mut self,
        context: Arc<Mutex<Context>>,
        subscribe_topic: SubscribeTopic,
    ) {
        self.subscriptions.push(subscribe_topic);
        let mut mutex = context.as_ref().lock().ok().unwrap();
        mutex.update_session(self);
    }
    pub fn remove_subscription(&mut self, context: Arc<Mutex<Context>>, topic: String) {
        self.subscriptions.retain(|s| s.topic != topic);
        let mut mutex = context.as_ref().lock().ok().unwrap();
        mutex.update_session(self);
    }
    pub fn keep_alive(&self) -> u16 {
        self.keep_alive
    }
    pub fn will_retain(&self) -> bool {
        self.will_retain
    }
    pub fn will_topic(&self) -> &Option<String> {
        &self.will_topic
    }
    pub fn will_message(&self) -> &Option<Vec<u8>> {
        &self.will_message
    }
    pub fn will_qos(&self) -> u8 {
        self.will_qos
    }
}
