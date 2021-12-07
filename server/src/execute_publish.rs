use std::sync::{Mutex, Arc};

use structs::publish::Publish;

use crate::{client_session::ClientSession, context::Context};


pub fn execute_publish(context: Arc<Mutex<Context>>, publish: &Publish, _client_session: &mut ClientSession) {
    let topic = publish.topic_name.clone();

    let mutex = context.as_ref().lock().ok().unwrap();
    
    let mut vec = Vec::new();
    for (_, other_client_session) in &mutex.session_map {
        let lock = other_client_session.as_ref().lock().ok().unwrap();
        for s in &lock.subscriptions {
            if topic_match(&topic, &s.topic) {
                vec.push(other_client_session);
            }
        }
        drop(lock);
    }

    for c in vec {
        let message = Publish{ dup_flag: false, qos: 0, retain_flag: false, topic_name: topic.clone(), payload: publish.payload.clone() };

        let mut lock = c.as_ref().lock().ok().unwrap();
        message.write_to(&mut lock.tcp_stream).ok();
        drop(lock);
    }

}

fn topic_match(topic_name: &String, topic_regex: &String) -> bool {
    return *topic_name == *topic_regex;
}