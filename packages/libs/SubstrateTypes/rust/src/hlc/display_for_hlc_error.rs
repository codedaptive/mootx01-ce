use super::HLCError;

impl std::fmt::Display for HLCError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidWireLength(n) => {
                write!(f, "HLC wire length must be 16, got {n}")
            }
            Self::CounterExhausted => {
                write!(f, "HLC counter exhausted: no representable successor stamp")
            }
        }
    }
}
