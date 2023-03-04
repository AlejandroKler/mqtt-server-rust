use std::fs::{rename, File, OpenOptions};
use std::io::{BufRead, BufReader, Write};
use std::ops::Add;
use structs::fixed_header::FixedHeader;
use structs::puback::Puback;
use structs::publish::Publish;

#[derive(Debug)]
pub struct MessageStore {
    pub path: String,
}

pub const DEFAULT_PATH: &str = "message_store.txt";
pub const DEFAULT_RETAINED_PATH: &str = "retained_message_store.txt";
const SEPARATOR: &str = ",";
const LIKE_BREAK: &str = "\n";
const TEMP_SUFFIX: &str = "temp_";

impl MessageStore {
    pub fn save_publish_before_send(&mut self, client_id: String, publish: &Publish) {
        let mut file = OpenOptions::new()
            .append(true)
            .create(true)
            .open(&self.path)
            .unwrap();

        self.write_message(&mut file, client_id, publish);
    }

    pub fn save_retained_message(&mut self, publish: &Publish) {
        let topic_name = publish.topic_name.clone();
        let mut file = OpenOptions::new()
            .append(true)
            .create(true)
            .open(&self.path)
            .unwrap();

        if self.get_unacknowledged_messages(topic_name.clone()).len() > 0 {
            self.replace_messages(topic_name.clone(), publish);
            return
        }
        self.write_message(&mut file, topic_name.clone(), publish);
        println!("Se guardó el mensaje");
    }

    pub fn mark_as_acknowledged(&mut self, client_id: String, puback: &Puback) {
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
            let optional_message = self.read_message(&mut reader);
            if optional_message.is_none() {
                break;
            }

            let (client_id_read, indentifier_vec, publish) = optional_message.unwrap();

            if client_id_read == client_id
                && indentifier_vec[0] == puback.packet_identifier_msb
                && indentifier_vec[1] == puback.packet_identifier_lsb
            {
                continue; // Skip the message we want to delete
            }
            self.write_message(&mut temp_file, client_id_read, &publish);
        }

        // Replace the original file with the temporary file
        rename(&temp_file_name, &self.path).ok();
    }

    pub fn get_unacknowledged_messages(&mut self, client_id: String) -> Vec<Publish> {
        let file = OpenOptions::new().read(true).open(&self.path).unwrap();

        let mut reader = BufReader::new(file);

        let mut list: Vec<Publish> = Vec::new();
        loop {
            let optional_message = self.read_message(&mut reader);
            if optional_message.is_none() {
                break;
            }

            let (client_id_read, _, publish) = optional_message.unwrap();
            if client_id_read == client_id {
                list.push(publish);
            }
        }

        list
    }

    pub fn replace_messages(&mut self, key: String, new_publish: &Publish) {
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
            let optional_message = self.read_message(&mut reader);
            if optional_message.is_none() {
                break;
            }

            let (key_read, _, publish) = optional_message.unwrap();

            if key_read == key {
                self.write_message(&mut temp_file, key_read, &new_publish);
                continue; // Skip the message we want to delete
            }
            self.write_message(&mut temp_file, key_read, &publish);
        }

        // Replace the original file with the temporary file
        rename(&temp_file_name, &self.path).ok();
    }

    pub fn remove_messages(&mut self, key: String) {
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
            let optional_message = self.read_message(&mut reader);
            if optional_message.is_none() {
                break;
            }

            let (client_id_read, _, publish) = optional_message.unwrap();

            if client_id_read == key {
                continue; // Skip the message we want to delete
            }
            self.write_message(&mut temp_file, client_id_read, &publish);
        }

        // Replace the original file with the temporary file
        rename(&temp_file_name, &self.path).ok();
    }

    fn write_message(&mut self, file: &mut File, key: String, publish: &Publish) {
        file.write(key.as_bytes()).ok();
        file.write(SEPARATOR.as_ref()).ok();

        file.write(&[publish.packet_identifier_msb, publish.packet_identifier_lsb])
            .ok();
        file.write(SEPARATOR.as_ref()).ok();

        publish.write_to(file).ok();
        file.write(LIKE_BREAK.as_ref()).ok();
    }

    fn read_message(&mut self, reader: &mut BufReader<File>) -> Option<(String, Vec<u8>, Publish)> {
        // Read client id
        let mut client_id_vec: Vec<u8> = Vec::new();
        let client_id_size = reader
            .read_until(SEPARATOR.as_bytes()[0], &mut client_id_vec)
            .ok();
        if client_id_size.is_none() || client_id_size.unwrap() == 0 {
            return None; // We reached the end of the file
        }
        client_id_vec.remove(client_id_vec.len() - 1);
        let client_id_read = String::from_utf8(client_id_vec).unwrap();

        // Read identifier
        let mut identifier_vec: Vec<u8> = Vec::new();
        reader
            .read_until(SEPARATOR.as_bytes()[0], &mut identifier_vec)
            .ok();
        identifier_vec.remove(identifier_vec.len() - 1);

        // Read publish
        let fixed_header = FixedHeader::read_from(reader).ok().unwrap();
        let publish = Publish::read_from(reader, &fixed_header).ok().unwrap();

        // Read break line
        let mut break_line_vec: Vec<u8> = Vec::new();
        reader
            .read_until(LIKE_BREAK.as_bytes()[0], &mut break_line_vec)
            .ok();

        Some((client_id_read, identifier_vec, publish))
    }
}

#[cfg(test)]
mod tests {
    use crate::message_store::MessageStore;
    use std::fs::remove_file;
    use structs::puback::Puback;
    use structs::publish::Publish;
    use structs::utils::create_packet_identifier;

    #[test]
    fn all_message_store_funtions_work_as_expected() {
        let path = "test_message_store.txt".to_string();
        remove_file(path.clone()).ok();
        let mut message_store = MessageStore { path: path.clone() };

        // Save some messages
        let publish1 = publish_builder("a payload".as_bytes().to_vec());
        message_store.save_publish_before_send("client1".to_string(), &publish1);

        let publish2 = publish_builder("payload, with comma".as_bytes().to_vec());
        message_store.save_publish_before_send("client2".to_string(), &publish2);

        let publish3 = publish_builder("publish3".as_bytes().to_vec());
        message_store.save_publish_before_send("client3".to_string(), &publish3);

        let publish4 = publish_builder("publish4".as_bytes().to_vec());
        message_store.save_publish_before_send("client2".to_string(), &publish4);

        // Should had 2 message for this client
        let result1 = message_store.get_unacknowledged_messages("client2".to_string());
        assert_eq!(result1.len(), 2);
        assert_eq!(
            result1[0].payload,
            "payload, with comma".as_bytes().to_vec()
        );
        assert_eq!(result1[1].payload, "publish4".as_bytes().to_vec());

        // Mark some messages as acknowledged
        message_store.mark_as_acknowledged(
            "client1".to_string(),
            &Puback {
                packet_identifier_msb: publish1.packet_identifier_msb,
                packet_identifier_lsb: publish1.packet_identifier_lsb,
            },
        );
        message_store.mark_as_acknowledged(
            "client2".to_string(),
            &Puback {
                packet_identifier_msb: publish2.packet_identifier_msb,
                packet_identifier_lsb: publish2.packet_identifier_lsb,
            },
        );

        // Should had one message for this client
        let result2 = message_store.get_unacknowledged_messages("client2".to_string());
        assert_eq!(result2.len(), 1);
        assert_eq!(result2[0].payload, "publish4".as_bytes().to_vec());

        remove_file(path).ok();
    }

    fn publish_builder(payload: Vec<u8>) -> Publish {
        let (msb, lsb) = create_packet_identifier();
        Publish {
            dup_flag: false,
            qos: 1,
            retain_flag: false,
            topic_name: "topic_name".to_string(),
            packet_identifier_msb: msb,
            packet_identifier_lsb: lsb,
            payload,
        }
    }
}
