use std::io::{stdin,stdout,Write};
use std::str::FromStr;
use structs::connect::Connect;
use structs::publish::Publish;
use structs::subscribe::{Subscribe, SubscribeTopic};
use crate::read_message::read_messages;
use crate::server_client::ServerSession;

pub fn menu_start(server_session: &mut ServerSession) -> std::io::Result<()> {
    loop {
        let mut input = String::new();
        println!("1- Connect \n2- Subscribe \n3- Publish\n9- Exit");
        let _ = stdout().flush();
        stdin().read_line(&mut input).expect("Did not enter a correct string");

        match input.trim() {
            "1" => send_connect(server_session)?,
            "2" => send_subscribe(server_session)?,
            "3" => send_publish(server_session)?,
            "9" => break,
            _ => {println!("Wrong code")}
        }
    }

    Ok(())
}

fn send_publish(mut server_session: &mut ServerSession) -> std::io::Result<()> {
    let topic_name = get_string_stdin_line("Ingrese el nombre del tópico: ");
    let dup_flag = get_bool_stdin_line("Ingrese el dup flag: ");
    let qos = u8::from_str(get_string_stdin_line("Ingrese el nivel de QoS: ").trim()).unwrap();
    let retain_flag = get_bool_stdin_line("Ingrese el retain_flag: ");
    let payload = get_string_stdin_line("Ingrese el payload: ").to_string().into_bytes();

    let publish = Publish {
        dup_flag,
        qos,
        retain_flag,
        topic_name,
        packet_identifier_msb: 0,
        packet_identifier_lsb: 10,
        payload
    };

    publish.write_to(&mut server_session.tcp_stream)?;
    read_messages(&mut server_session)?;

    Ok(())
}

fn send_connect(mut server_session: &mut ServerSession) -> std::io::Result<()> {
    let username = get_string_stdin_line("Username: ");
    let password = get_string_stdin_line("Password: ");
    let clean_session = get_bool_stdin_line("Clean session: ");
    let keep_alive = u16::from_str(get_string_stdin_line("Keep alive: ").trim()).unwrap();
    let client_id = get_string_stdin_line("Client id: ");
    let will_retain = get_bool_stdin_line("Will retain: ");
    let will_topic = get_string_stdin_line("Will topic: ");
    let will_message = get_string_stdin_line("Will message: ");
    let qos = u8::from_str(get_string_stdin_line("QoS: ").trim()).unwrap();


    let connect = Connect {
        protocol: "MQTT".to_string(),
        protocol_level: 4,
        username: Some(username),
        password: Some(password.into_bytes()),
        clean_session,
        keep_alive: keep_alive as u16,
        client_id,
        will_retain,
        will_topic: Some(will_topic),
        will_message: Some(will_message.into_bytes()),
        qos
    };

    connect.write_to(&mut server_session.tcp_stream)?;

    read_messages(&mut server_session)?;

    Ok(())
}


fn send_subscribe(mut server_session: &mut ServerSession) -> std::io::Result<()> {
    let mut subscribe_topics = Vec::new();

    let topic_name = get_string_stdin_line("Ingresá el nombre del tópico: ");
    let qos = u8::from_str(get_string_stdin_line("Ingresá el nivel de QoS: ").trim()).unwrap();

    subscribe_topics.push(SubscribeTopic { topic_filter: topic_name, qos });
    loop {
        let topic_name = get_string_stdin_line("Ingresá el nombre del tópico o enter para salir: ");
        if topic_name == "" {
            break;
        }
        let qos = u8::from_str(get_string_stdin_line("Ingresá el nivel de QoS: ").trim()).unwrap();

        subscribe_topics.push(SubscribeTopic { topic_filter: topic_name, qos });
    }

    let subscribe = Subscribe {
        payload: subscribe_topics
    };

    subscribe.write_to(&mut server_session.tcp_stream)?;
    read_messages(&mut server_session)?;

    Ok(())
}

fn get_string_stdin_line(input_string: &str) -> String {
    let mut input = String::new();
    println!("{}", input_string);
    let _ = stdout().flush();
    stdin().read_line(&mut input).expect("Did not enter a correct string");
    input.pop();
    return input;
}

fn get_bool_stdin_line(input_string: &str) -> bool {
    let mut input = String::new();
    println!("{}", input_string);
    let _ = stdout().flush();
    stdin().read_line(&mut input).expect("Did not enter a correct string");
    input.pop();
    return input == "true";
}