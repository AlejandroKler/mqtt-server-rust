use std::io::{Read, Write};

#[derive(Debug)]
pub struct Subscribe<> {
    pub payload: Vec<SubscribeTopic>
}

#[derive(Debug)]
pub struct SubscribeTopic {
    pub topic_filter: String,
    pub qos: u8,
}

impl Subscribe {
    pub fn read_from(stream: &mut dyn Read) -> std::io::Result<Subscribe> {
        let mut payload: Vec<SubscribeTopic> = Vec::new();
        payload.push(SubscribeTopic::read_from(stream).unwrap());
        Ok(Subscribe{payload})
    }
}

impl SubscribeTopic {
    pub fn read_from(stream: &mut dyn Read) -> std::io::Result<SubscribeTopic> {
        let mut buffer = [0u8];
        stream.read_exact(&mut buffer)?;
        stream.read_exact(&mut buffer)?;
        let topic_length = u8::from_be_bytes(buffer);

        // Leo nombre del tópico
        let mut topic_buf = vec![0; topic_length as usize];
        stream.read_exact(&mut topic_buf)?;
        let topic_str = std::str::from_utf8(&topic_buf).expect("Error al leer el topico");
        let topic = topic_str.to_owned();

        stream.read_exact(&mut buffer)?;
        let qos = u8::from_be_bytes(buffer);

        Ok(SubscribeTopic{ topic_filter: topic, qos })
    }
}


pub struct Suback {
    pub code: Vec<SubscribeReturnCodes>
}

impl Suback {
    pub fn write_to(&self, stream: &mut dyn Write) -> std::io::Result<()> {
        for codes in &self.code {
            codes.write_to(stream)
        }
        Ok(())
    }
}

#[derive(Debug)]
pub enum SubscribeReturnCodes {
    Success(QoS),
    Failure,
}

impl SubscribeReturnCodes {
    pub fn write_to(&self, stream: &mut dyn Write) -> std::io::Result<()> {
        if code == 0x80 {
            stream.write(&*SubscribeReturnCodes::Failure.to_u8());
        } else {
            stream.write(&*SubscribeReturnCodes::Success(QoS::from_u8(code)?).to_u8())
        }
        Ok(())
    }

    pub fn to_u8(&self) -> u8 {
        match *self {
            SubscribeReturnCodes::Failure => 0x80,
            SubscribeReturnCodes::Success(qos) => qos.to_u8(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum QoS {
    AtMostOnce,
    AtLeastOnce,
}

impl QoS {
    pub fn to_u8(&self) -> u8 {
        match *self {
            QoS::AtMostOnce => 0,
            QoS::AtLeastOnce => 1,
        }
    }

    pub fn from_u8(byte: u8) -> std::io::Result<QoS> {
        match byte {
            0 => Ok(QoS::AtMostOnce),
            1 => Ok(QoS::AtLeastOnce),
            n => Err(Error::InvalidQos(n)),
        }
    }
}