use super::GSetError;

impl std::fmt::Display for GSetError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::IdCollision { id } => write!(f, "audit entry id collision: {id:02x?}"),
        }
    }
}
