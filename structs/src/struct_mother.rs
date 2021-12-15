use crate::connect::Connect;
use crate::publish::Publish;
use crate::subscribe::{Subscribe, SubscribeTopic};
use crate::unsubscribe::{Unsubscribe, UnsubscribeTopic};

pub fn connect() -> Connect {
    return Connect {
        protocol: "MQTT".to_owned(),
        protocol_level: 4,
        username: Some("username".to_string()),
        password: Some([1u8, 2u8, 3u8, 4u8].to_vec()),
        will_retain: true,
        qos: 1,
        clean_session: false,
        keep_alive: 120,
        client_id: "random_client_id".to_owned(),
        will_topic: Some("will-topic".to_owned()),
        will_message: Some([12u8, 14u8].to_vec()),
    };
}

pub fn subscribe() -> Subscribe {
    let mut payload = Vec::new();
    payload.push(SubscribeTopic {
        topic_filter: "a/b".to_string(),
        qos: 1,
    });
    return Subscribe { payload, packet_identifier_msb: 0, packet_identifier_lsb: 10 };
}

pub fn publish() -> Publish {
    Publish {
        dup_flag: false,
        qos: 0,
        retain_flag: false,
        topic_name: "a/b".to_string(),
        packet_identifier_msb: 0,
        packet_identifier_lsb: 10,
        payload: vec![1]
    }
}

pub fn unsubscribe() -> Unsubscribe {
    let mut payload = Vec::new();
    payload.push(UnsubscribeTopic { topic_filter: "a/b".to_string()});
    payload.push(UnsubscribeTopic { topic_filter: "asd/bcd".to_string()});
    return Unsubscribe {payload, packet_identifier_msb: 0, packet_identifier_lsb: 10}
}