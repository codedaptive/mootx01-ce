use super::Fingerprint256Error;

impl std::fmt::Display for Fingerprint256Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidWireLength(n) => {
                write!(f, "fingerprint wire length must be 32, got {n}")
            }
        }
    }
}
