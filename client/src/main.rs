use std::io::Write;
use std::net::TcpStream;
use structs::struct_mother::*;

fn main() -> Result<(), ()> {
    let address = "127.0.0.1:5000".to_owned();
    println!("Conectándome a {:?}", address);
    client_run(&address).unwrap();
    Ok(())
}

fn client_run(address: &str) -> std::io::Result<()> {
    let mut socket = TcpStream::connect(address)?;

    let byte = (160_u8).to_be_bytes(); // 128
    socket.write_all(&byte).expect("Error when tried to send message.");

    let protocol = unsubscribe();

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
