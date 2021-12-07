use structs::subscribe::Subscribe;

use crate::client_session::ClientSession;



pub fn execute_subscribe(subscribe: &Subscribe, client_session: &mut ClientSession) {
    for topic in &subscribe.payload {
        client_session.subscriptions.push(crate::client_session::Subscription {
             topic: topic.topic_filter.clone(), qos: topic.qos 
        })
    }
}