use super::*;

impl fmt::Display for DaemonCallError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            DaemonCallError::Transport(msg) => write!(f, "{msg}"),
            DaemonCallError::Refused { code, message } if code.is_empty() => write!(f, "refused: {message}"),
            DaemonCallError::Refused { code, message } => write!(f, "refused ({code}): {message}"),
        }
    }
}
