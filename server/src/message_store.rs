use structs::puback::Puback;
use structs::publish::Publish;

#[derive(Debug)]
pub struct MessageStore {
    pub messages: Vec<u8>,
}

impl MessageStore {
    pub fn save_publish_before_send(&mut self, _client_id: String, _publish: &Publish) {
        // TODO
    }

    pub fn mark_as_acknowledged(&mut self, _client_id: String, _puback: &Puback) {
        // TODO
    }

    pub fn get_unacknowledged_messages(&mut self, _client_id: String) -> Vec<Publish> {
        // TODO
        Vec::new()
    }
}
