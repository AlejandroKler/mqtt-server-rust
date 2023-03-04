use std::{error, fmt};

#[derive(Debug, Clone)]
pub struct ShouldDisconnect {}

impl fmt::Display for ShouldDisconnect {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "should disconnect client")
    }
}

impl error::Error for ShouldDisconnect {
    fn source(&self) -> Option<&(dyn error::Error + 'static)> {
        None
    }
}

#[derive(Debug)]
pub struct MyError {
    message: String,
}

impl MyError {
    pub(crate) fn new(message: &str) -> MyError {
        MyError {
            message: message.to_string(),
        }
    }
}

impl fmt::Display for MyError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}", self.message)
    }
}

impl error::Error for MyError {}
