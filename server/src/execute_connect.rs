use std::collections::HashMap;
use std::io::{Error, ErrorKind};
use std::net::TcpStream;
use std::sync::{Arc, Mutex, MutexGuard};

use crate::client_session::ClientSession;
use crate::context::Context;
use crate::disconnect;
use crate::message_store::MessageStore;
use rand::{thread_rng, Rng};
use structs::connack::Connack;
use structs::connect::Connect;
use tracing::info;

/// Given a context and a tcp stream, this will validate that the username and password of the
/// Connect packet are authenticated and if the protocol is met, Conack is returned.

pub fn execute_connect(
    context: Arc<Mutex<Context>>,
    message_store: Arc<Mutex<MessageStore>>,
    connect: &Connect,
    tcp_stream: TcpStream,
) -> std::io::Result<Arc<Mutex<ClientSession>>> {
    let mut mutex = context.as_ref().lock().ok().unwrap();
    let mut client_id = connect.client_id.clone();
    let mut clean_session = connect.clean_session;
    if client_id.is_empty() {
        clean_session = true;
        client_id = get_random_client_id(&mut mutex);
        info!("Generating client id {}", client_id);
    }

    let (new_client_session, session_present) =
        manage_session(&mut mutex, &client_id, clean_session, tcp_stream);

    // Update context map
    let arc = Arc::new(Mutex::new(new_client_session));
    mutex.add_to_session_map(client_id.to_string(), arc.clone());
    let arc_client_session = arc.clone();
    let mut client_session = arc_client_session.as_ref().lock().ok().unwrap();
    update_client_session(&mut client_session, connect);

    let mut connack = Connack {
        session_present,
        return_code: 0,
    };

    // Validations
    if !login(&mutex.authentication_map, connect) {
        info!(
            "Client fail authentication using username {:?}",
            connect.username
        );
        connack = Connack {
            session_present: false,
            return_code: 4, // bad username or password
        };
    }

    if connect.protocol_level != 4 {
        connack = Connack {
            session_present: false,
            return_code: 1, // unacceptable protocol level
        };
    }
    if connect.client_id.is_empty() && !connect.clean_session {
        connack = Connack {
            session_present: false,
            return_code: 2, // identifier rejected
        };
    }

    info!(
        "Sending {:?} to client {}",
        connack, client_session.client_id
    );
    connack.write_to(&mut client_session.tcp_stream).ok();

    if connack.return_code != 0 {
        disconnect(arc);
        return Err(Error::new(ErrorKind::Other, "Error connecting"));
    }

    if !clean_session {
        send_unacknowledged_messages(message_store, &mut client_session);
    } else {
        let mut message_store_mutex = message_store.as_ref().lock().ok().unwrap();
        message_store_mutex.remove_messages(client_session.client_id.to_string());
    }

    Ok(arc)
}

fn send_unacknowledged_messages(
    message_store: Arc<Mutex<MessageStore>>,
    client_session: &mut MutexGuard<ClientSession>,
) {
    let mut message_store_mutex = message_store.as_ref().lock().ok().unwrap();
    let messages =
        &mut message_store_mutex.get_unacknowledged_messages(client_session.client_id.to_string());
    for m in messages {
        m.dup_flag = true; // TODO check if this is correct
        m.write_to(&mut client_session.tcp_stream).ok();
    }
}

fn update_client_session(client_session: &mut MutexGuard<ClientSession>, connect: &Connect) {
    client_session.keep_alive = connect.keep_alive;
    client_session.will_retain = connect.will_retain;
    client_session.will_topic = connect.will_topic.clone();
    client_session.will_message = connect.will_message.clone();
    client_session.will_qos = connect.qos;
}

fn login(authentication_map: &HashMap<String, String>, connect: &Connect) -> bool {
    if connect.username.is_none() || connect.password.is_none() {
        return false;
    }
    let password = authentication_map.get(connect.username.as_ref().unwrap());
    return password.is_some()
        && password.unwrap().as_bytes() == connect.password.as_ref().unwrap().as_slice();
}

fn manage_session(
    mutex: &mut MutexGuard<Context>,
    client_id: &str,
    connect_clean_session: bool,
    tcp_stream: TcpStream,
) -> (ClientSession, bool) {
    let option_session = mutex.get_from_session_map(client_id);

    let new_client_session;
    let mut session_present = false;
    if let Some(arc_old_session) = option_session {
        let locked_client_session = arc_old_session.lock();
        let old_session = locked_client_session.as_deref().unwrap();

        // We should not restore session if clean_session is set to 1
        if connect_clean_session || old_session.clean_session {
            new_client_session = ClientSession::create(tcp_stream, client_id.to_string());
        } else {
            new_client_session =
                ClientSession::restore_session(old_session, tcp_stream, client_id.to_string());
            session_present = true;
        }
        drop(locked_client_session);
    } else {
        new_client_session = ClientSession::create(tcp_stream, client_id.to_string());
    }
    (new_client_session, session_present)
}

/// We can't use UUID crate, only rand.

fn get_random_client_id(mutex: &mut MutexGuard<Context>) -> String {
    loop {
        let distr = rand::distributions::Uniform::new_inclusive(1_u32, 1000000_u32);
        let mut rng = thread_rng();
        let a = rng.sample(distr);
        let client_id = format!("autogenerated.{}", a);
        if mutex.get_from_session_map(&client_id).is_none() {
            return client_id;
        }
    }
}

#[cfg(test)]
mod tests_authentication {
    use crate::execute_connect::login;
    use std::collections::HashMap;
    use structs::connect::Connect;

    #[test]
    fn should_succeed_if_user_and_pass_is_ok() {
        // Given
        let username = "user1".to_string();
        let password = "password1".to_string();

        let mut authentication_map: HashMap<String, String> = HashMap::new();
        authentication_map.insert("user1".to_string(), "password1".to_string());
        authentication_map.insert("user2".to_string(), "password2".to_string());

        // When
        let result = login(
            &authentication_map,
            &Connect {
                protocol: "MQTT".to_string(),
                protocol_level: 4,
                username: Some(username),
                password: Some(password.as_bytes().to_vec()),
                clean_session: false,
                keep_alive: 0,
                client_id: "".to_string(),
                will_retain: false,
                will_topic: None,
                will_message: None,
                qos: 0,
            },
        );

        // Then
        assert_eq!(true, result);
    }

    #[test]
    fn should_not_succeed_if_user_dont_exist() {
        // Given
        let username = "user3".to_string();
        let password = "password3".to_string();

        let mut authentication_map: HashMap<String, String> = HashMap::new();
        authentication_map.insert("user1".to_string(), "password1".to_string());
        authentication_map.insert("user2".to_string(), "password2".to_string());

        // When
        let result = login(
            &authentication_map,
            &Connect {
                protocol: "MQTT".to_string(),
                protocol_level: 4,
                username: Some(username),
                password: Some(password.as_bytes().to_vec()),
                clean_session: false,
                keep_alive: 0,
                client_id: "".to_string(),
                will_retain: false,
                will_topic: None,
                will_message: None,
                qos: 0,
            },
        );

        // Then
        assert_eq!(false, result);
    }

    #[test]
    fn should_not_succeed_if_pass_is_incorrect() {
        // Given
        let username = "user1".to_string();
        let password = "password2".to_string();

        let mut authentication_map: HashMap<String, String> = HashMap::new();
        authentication_map.insert("user1".to_string(), "password1".to_string());
        authentication_map.insert("user2".to_string(), "password2".to_string());

        // When
        let result = login(
            &authentication_map,
            &Connect {
                protocol: "MQTT".to_string(),
                protocol_level: 4,
                username: Some(username),
                password: Some(password.as_bytes().to_vec()),
                clean_session: false,
                keep_alive: 0,
                client_id: "".to_string(),
                will_retain: false,
                will_topic: None,
                will_message: None,
                qos: 0,
            },
        );

        // Then
        assert_eq!(false, result);
    }
}
