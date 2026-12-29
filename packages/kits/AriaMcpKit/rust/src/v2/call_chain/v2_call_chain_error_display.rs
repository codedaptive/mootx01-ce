use super::V2CallChainError;

impl std::fmt::Display for V2CallChainError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::DuplicateConcernName(n) => write!(f, "duplicate concern name: {n}"),
            Self::DuplicateTransformPosition(p) => write!(f, "duplicate transform position: {p}"),
            Self::DuplicateIngressPosition(p) => write!(f, "duplicate ingress position: {p}"),
            Self::DuplicateEgressPosition(p) => write!(f, "duplicate egress position: {p}"),
        }
    }
}
