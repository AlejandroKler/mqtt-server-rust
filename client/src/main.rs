mod subscribe;
mod connect;

use std::io::Write;
use std::net::TcpStream;
use crate::connect::Connect;
use crate::subscribe::{Subscribe, SubscribeTopic};

fn main() -> Result<(), ()> {
    let address = "127.0.0.1:5000".to_owned();
    println!("Conectándome a {:?}", address);
    client_run(&address).unwrap();
    Ok(())
}

fn client_run(address: &str) -> std::io::Result<()> {
    let mut socket = TcpStream::connect(address)?;

    let byte = (128 as u8).to_be_bytes(); // 128
    socket.write(&byte)?;

    /*
    let protocol = Connect{
        protocol: "MQTT".to_owned(),
        username: None,
        password: Some("asd".to_owned()),
        will_retain: true,
        qos: 1,
        will_flag: false,
        clean_session: true
    };
    */

    let mut v = Vec::new();
    v.push(SubscribeTopic { topic_filter: "a/b".to_string(), qos: 0 });
    let protocol = Subscribe { payload: v};

    println!("Enviando: {:?}", protocol);
    protocol.write_to(&mut socket).unwrap();
    Ok(())
}

#[cfg(test)]
mod tests {
    #[test]
    fn test_sample_client() {
        assert_eq!(1, 1)
    }
}
