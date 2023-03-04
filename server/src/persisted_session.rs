use std::io::{Read, Write};
use structs::remaining_length::{from_bytes_to_size, write_size_in_stream};
use structs::subscribe::SubscribeTopic;
use structs::utils::{
    read_encoded_bytes, read_encoded_string, write_encoded_bytes, write_encoded_string,
};

pub struct PersistedSession {
    pub client_id: String,
    pub clean_session: bool,
    pub subscriptions: Vec<SubscribeTopic>,
    pub keep_alive: u16,
    pub will_retain: bool,
    pub will_topic: Option<String>,
    pub will_message: Option<Vec<u8>>,
    pub will_qos: u8,
}

impl PersistedSession {
    pub fn read_from(stream: &mut dyn Read) -> std::io::Result<PersistedSession> {
        let client_id = read_encoded_string(stream);

        let mut buffer = [0u8];
        stream.read_exact(&mut buffer)?;
        let clean_session = buffer[0] != 0;

        let mut subscriptions = Vec::new();
        let mut subscriptions_count = from_bytes_to_size(stream).unwrap();
        while subscriptions_count > 0 {
            let subscribe_topic = SubscribeTopic::read_from(stream)?;
            subscriptions_count -= subscribe_topic.size() as u32;
            subscriptions.push(subscribe_topic);
        }

        let mut buffer = [0u8; 2];
        stream.read_exact(&mut buffer)?;
        let keep_alive = u16::from_be_bytes(buffer);

        let mut buffer = [0u8];
        stream.read_exact(&mut buffer)?;
        let will_retain = buffer[0] != 0;

        let mut buffer = [0u8];
        stream.read_exact(&mut buffer)?;
        let mut will_topic = None;
        if buffer[0] != 0 {
            will_topic = Some(read_encoded_string(stream));
        }

        let mut buffer = [0u8];
        stream.read_exact(&mut buffer)?;
        let mut will_message = None;
        if buffer[0] != 0 {
            will_message = Some(read_encoded_bytes(stream));
        }

        let mut buffer = [0u8];
        stream.read_exact(&mut buffer)?;
        let will_qos = buffer[0];

        Ok(PersistedSession {
            client_id,
            clean_session,
            subscriptions,
            keep_alive,
            will_retain,
            will_topic,
            will_message,
            will_qos,
        })
    }

    pub fn write_to(&self, stream: &mut dyn Write) -> std::io::Result<()> {
        write_encoded_string(stream, &self.client_id);

        let mut buffer = 0_u8.to_be_bytes();
        if self.clean_session {
            buffer = 1_u8.to_be_bytes();
        }
        stream.write_all(&buffer)?;

        let mut subscriptions_count = 0;
        for subscribe_topic in &self.subscriptions {
            subscriptions_count += subscribe_topic.size();
        }
        write_size_in_stream(stream, &(subscriptions_count as u32));
        for subscribe_topic in &self.subscriptions {
            subscribe_topic.write_to(stream)?;
        }

        let keep_alive_bytes = self.keep_alive.to_be_bytes();
        stream.write_all(&keep_alive_bytes)?;

        let mut buffer = 0_u8.to_be_bytes();
        if self.will_retain {
            buffer = 1_u8.to_be_bytes();
        }
        stream.write_all(&buffer)?;

        let mut buffer = 0_u8.to_be_bytes();
        if self.will_topic.is_some() {
            buffer = 1_u8.to_be_bytes();
            stream.write_all(&buffer)?;
            write_encoded_string(stream, self.will_topic.as_ref().unwrap());
        } else {
            stream.write_all(&buffer)?;
        }

        let mut buffer = 0_u8.to_be_bytes();
        if self.will_message.is_some() {
            buffer = 1_u8.to_be_bytes();
            stream.write_all(&buffer)?;
            write_encoded_bytes(stream, self.will_message.as_ref().unwrap());
        } else {
            stream.write_all(&buffer)?;
        }

        let buffer = self.will_qos.to_be_bytes();
        stream.write_all(&buffer)?;

        Ok(())
    }
}

#[cfg(test)]
mod tests {

    use crate::persisted_session::PersistedSession;
    use crate::stream_wrapper::StreamWrapper;
    use std::io::Cursor;
    use structs::subscribe::SubscribeTopic;

    #[test]
    fn parse() {
        let stream = &mut StreamWrapper::new_with_cursor(Cursor::new(Vec::new()));

        // Given
        let subscriptions = vec![
            SubscribeTopic {
                topic: "topic/1".to_string(),
                qos: 1,
            },
            SubscribeTopic {
                topic: "topic/2".to_string(),
                qos: 0,
            },
        ];
        let session = PersistedSession {
            client_id: "client_id".to_string(),
            clean_session: false,
            subscriptions,
            keep_alive: 3,
            will_retain: false,
            will_topic: Some("topic".to_string()),
            will_message: Some(vec![1, 2, 3]),
            will_qos: 1,
        };

        // When
        session.write_to(stream.write()).ok();
        stream.set_position(0); // Restart cursor position in stream
        let result = PersistedSession::read_from(stream.read()).unwrap();

        // Then
        assert_eq!(session.client_id, result.client_id);
        assert_eq!(session.clean_session, result.clean_session);
        assert_eq!(session.subscriptions.len(), result.subscriptions.len());
        assert_eq!(
            session.subscriptions[0].topic,
            result.subscriptions[0].topic
        );
        assert_eq!(session.subscriptions[0].qos, result.subscriptions[0].qos);
        assert_eq!(
            session.subscriptions[1].topic,
            result.subscriptions[1].topic
        );
        assert_eq!(session.subscriptions[1].qos, result.subscriptions[1].qos);
        assert_eq!(session.keep_alive, result.keep_alive);
        assert_eq!(session.will_retain, result.will_retain);
        assert_eq!(session.will_topic, result.will_topic);
        assert_eq!(session.will_message, result.will_message);
        assert_eq!(session.will_qos, result.will_qos);
    }
}
