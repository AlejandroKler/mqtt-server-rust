use std::io::{Write};

impl Connect {
    pub fn write_to(&self, stream: &mut dyn Write) -> std::io::Result<()> {
        let header: u8 = 0b00010000;
        let mut length: usize = 6 + 1 + 1;
        let mut connect_flags: u8 = 0b00000000;
        if self.clean_session {
            connect_flags |= 0b10;
        };
        length += 2 + self.client_id.len();
        length += 2; // keep alive
        if let Some(username) = *self.username {
            connect_flags |= 0b10000000;
            length += username.len();
            length += 2;
        };
        if let Some(password) = self.password {
            connect_flags |= 0b01000000;
            length += password.len();
            length += 2;
        };
        if let Some(last_will) = &self.last_will {
            connect_flags |= 0b00000100;
            connect_flags |= last_will.qos.to_u8() << 3;
            if last_will.retain {
                connect_flags |= 0b00100000;
            };
            length += last_will.message.len();
            length += last_will.topic.len();
            length += 4;
        };

        stream.write(*header);

        stream.write(*connect_flags);
        stream.write(*self.keep_alive);

        stream.write(*self.client_id);

        if let Some(last_will) = &self.last_will {
            stream.write(*last_will.topic);
            stream.write(*last_will.message);
        };

        if let Some(username) = *self.username {
            stream.write(*username);
        };
        if let Some(password) = self.password {
            stream.write(*self.password);
        };

        Ok(write_len)
    }
}