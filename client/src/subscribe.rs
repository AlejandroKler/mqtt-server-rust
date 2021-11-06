use std::io::{Write};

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
    pub fn write_to(&self, stream: &mut dyn Write) -> std::io::Result<()> {
        for subscribe_topic in &self.payload {
            subscribe_topic.write_to(stream);
        }
        Ok(())
    }
}

impl SubscribeTopic {
    pub fn write_to(&self, stream: &mut dyn Write) -> std::io::Result<()> {
        let byte0 = (0 as u8).to_be_bytes(); // Length MSB (0)
        let byte1 = (3 as u8).to_be_bytes(); // Length LSB (3)

        stream.write(&byte0)?;
        stream.write(&byte1)?;

        stream.write(&self.topic_filter.as_bytes())?;

        let qos = (self.qos as u8).to_be_bytes();
        stream.write(&qos)?;

        Ok(())
    }
}