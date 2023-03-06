use std::{error, fmt};

#[derive(Debug, Clone)]
pub struct ShouldDeleteSession {}

impl fmt::Display for ShouldDeleteSession {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "should delete session")
    }
}

impl error::Error for ShouldDeleteSession {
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
