use crate::persisted_session::PersistedSession;
use std::fs::{rename, File, OpenOptions};
use std::io::{BufRead, BufReader, Write};
use std::ops::Add;

#[derive(Debug)]
pub struct SessionStore {
    pub path: String,
}

pub const DEFAULT_PATH: &str = "session_store.txt";
const LIKE_BREAK: &str = "\n";
const TEMP_SUFFIX: &str = "temp_";

impl SessionStore {
    pub fn new() -> SessionStore {
        SessionStore {
            path: DEFAULT_PATH.to_string(),
        }
    }

    pub fn get_all(&mut self) -> Vec<PersistedSession> {
        let mut persisted_sessions = Vec::new();
        let file = OpenOptions::new().read(true).open(&self.path).unwrap();
        let mut reader = BufReader::new(file);
        loop {
            let optional_message = self.read_session(&mut reader);
            match optional_message {
                Some(persisted_session) => persisted_sessions.push(persisted_session),
                None => break,
            }
        }
        persisted_sessions
    }

    pub fn save(&mut self, persisted_session: &PersistedSession) {
        let mut file = OpenOptions::new()
            .append(true)
            .create(true)
            .open(&self.path)
            .unwrap();

        self.write_session(&mut file, persisted_session);
    }

    pub fn remove(&mut self, client_id: String) {
        // Use a temporary file to avoid data loss in case of a crash
        let temp_file_name = TEMP_SUFFIX.to_string().add(&self.path);
        let mut temp_file = OpenOptions::new()
            .write(true)
            .create(true)
            .open(&temp_file_name)
            .unwrap();

        let file = OpenOptions::new().read(true).open(&self.path).unwrap();

        let mut reader = BufReader::new(file);
        loop {
            let optional_message = self.read_session(&mut reader);
            match optional_message {
                Some(persisted_session) => {
                    if persisted_session.client_id == client_id {
                        continue; // Skip the message we want to delete
                    }
                    self.write_session(&mut temp_file, &persisted_session);
                }
                None => break,
            }
        }

        // Replace the original file with the temporary file
        rename(&temp_file_name, &self.path).ok();
    }

    fn write_session(&mut self, file: &mut File, persisted_session: &PersistedSession) {
        persisted_session.write_to(file).ok();
        file.write(LIKE_BREAK.as_ref()).ok();
    }

    fn read_session(&mut self, reader: &mut BufReader<File>) -> Option<PersistedSession> {
        return match PersistedSession::read_from(reader) {
            Ok(persisted_session) => {
                // Read break line
                let mut break_line_vec: Vec<u8> = Vec::new();
                reader
                    .read_until(LIKE_BREAK.as_bytes()[0], &mut break_line_vec)
                    .ok();

                Some(persisted_session)
            }
            Err(_) => None,
        };
    }
}

#[cfg(test)]
mod tests {
    use crate::persisted_session::PersistedSession;
    use crate::session_store::SessionStore;
    use std::fs::remove_file;
    use structs::subscribe::SubscribeTopic;

    #[test]
    fn all_session_store_functions_work_as_expected() {
        let path = "test_session_store.txt".to_string();
        remove_file(path.clone()).ok();
        let mut session_store = SessionStore { path: path.clone() };

        // Save some sessions
        let session1 = session_builder("client1".to_string());
        session_store.save(&session1);

        let session2 = session_builder("client2".to_string());
        session_store.save(&session2);

        let session3 = session_builder("client3".to_string());
        session_store.save(&session3);

        // Should had 3 sessions
        let result1 = session_store.get_all();
        assert_eq!(result1.len(), 3);
        assert_eq!(result1[0].client_id, "client1".to_string());
        assert_eq!(result1[1].client_id, "client2".to_string());
        assert_eq!(result1[2].client_id, "client3".to_string());

        // Delete a session
        session_store.remove("client2".to_string());

        // Should had 2 sessions
        let result2 = session_store.get_all();
        assert_eq!(result2.len(), 2);
        assert_eq!(result2[0].client_id, "client1".to_string());
        assert_eq!(result2[1].client_id, "client3".to_string());

        remove_file(path).ok();
    }

    fn session_builder(client_id: String) -> PersistedSession {
        PersistedSession {
            client_id,
            clean_session: false,
            subscriptions: vec![SubscribeTopic {
                topic: "topic".to_string(),
                qos: 1,
            }],
            keep_alive: 3,
            will_retain: false,
            will_topic: Some("will_topic".to_string()),
            will_message: Some(vec![1, 2, 3]),
            will_qos: 1,
        }
    }
}
