use crate::connect::Connect;
use crate::subscribe::{Subscribe, SubscribeTopic};
use crate::unsubscribe::{Unsubscribe, UnsubscribeTopic};

pub fn connect() -> Connect {
    return Connect{
        protocol: "MQTT".to_owned(),
        username: None,
        password: Some("Asd".to_owned()),
        will_retain: true,
        qos: 1,
        will_flag: false,
        clean_session: true
    }
}

pub fn subscribe() -> Subscribe {
    let mut payload = Vec::new();
    payload.push(SubscribeTopic { topic_filter: "a/b".to_string(), qos: 1 });
    return Subscribe {payload}
}

pub fn unsubscribe() -> Unsubscribe {
    let mut payload = Vec::new();
    payload.push(UnsubscribeTopic { topic_filter: "a/b".to_string()});
    payload.push(UnsubscribeTopic { topic_filter: "asd/bcd".to_string()});
    return Unsubscribe {payload}
}