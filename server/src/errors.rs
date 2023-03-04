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
