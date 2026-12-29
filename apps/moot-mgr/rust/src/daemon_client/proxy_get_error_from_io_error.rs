use std::io;

use super::proxy_get_error::ProxyGetError;

impl From<io::Error> for ProxyGetError {
    fn from(error: io::Error) -> Self {
        // Socket timeouts can surface as WouldBlock on Unix, not just TimedOut.
        match error.kind() {
            io::ErrorKind::TimedOut | io::ErrorKind::WouldBlock => Self::Timeout,
            _ => Self::Io,
        }
    }
}
