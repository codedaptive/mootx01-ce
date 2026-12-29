use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SocketError {
    Syscall(String, i32),
    PathTooLong,
}

impl fmt::Display for SocketError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SocketError::Syscall(name, errno) => write!(f, "{name} failed with errno {errno}"),
            SocketError::PathTooLong => f.write_str("Unix socket path does not fit sun_path"),
        }
    }
}

impl std::error::Error for SocketError {}
