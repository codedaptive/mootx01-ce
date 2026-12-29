use super::BackendError;

impl std::fmt::Display for BackendError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Message(message) => f.write_str(message),
            Self::ReplyTooLarge { backend_name } => {
                write!(f, "backend {backend_name} reply exceeds 16 MiB")
            }
        }
    }
}
