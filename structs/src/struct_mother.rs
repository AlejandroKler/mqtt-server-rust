use crate::connect::Connect;
use crate::subscribe::{Subscribe, SubscribeTopic};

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
    payload.push(SubscribeTopic { topic_filter: "a/b".to_string(), qos: 0 });
    return Subscribe {payload}
}