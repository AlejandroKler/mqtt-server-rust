use std::io::Read;

pub struct Subscribe<> {
    pub payload: Vec<SubscribeTopic>
}

pub struct SubscribeTopic {
    pub topic_filter: LimitedString,
    pub qos: QoS,
}

impl SubscribeTopic {
    pub fn read_from(stream: &mut dyn Read) {
        let mut buffer = [0u8];
        stream.read_exact(&mut buffer)?;
        stream.read_exact(&mut buffer)?;
        let topic_length = u8::from_be_bytes(buffer);
        println!(topic_length);
    }
}