use super::SubstrateError;

impl std::fmt::Display for SubstrateError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidStateTransition { from, to, verb } => {
                write!(f, "invalid transition {from:?} --{verb}--> {to:?}")
            }
            Self::MissingLatticeAnchor => write!(f, "missing lattice anchor (I-16)"),
            Self::InvalidNounType => write!(f, "invalid noun type"),
            Self::RowNotFound(id) => write!(f, "row not found: {id:?}"),
            Self::ForbiddenStateCombination(s) => write!(f, "forbidden combination: {s}"),
            Self::AlreadyTombstoned(id) => write!(f, "row already tombstoned: {id:?}"),
            Self::CounterExhausted(e) => write!(f, "audit stamp refused: {e}"),
        }
    }
}
