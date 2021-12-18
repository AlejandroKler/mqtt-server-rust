use std::{error, fmt};


#[derive(Debug, Clone)]
pub struct ShouldDisconnect {

}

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