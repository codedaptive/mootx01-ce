use super::RowStateError;

impl std::fmt::Display for RowStateError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::IllegalTransition(s, v) => {
                // Emit the state-and-verb descriptor only, with no "illegal" prefix.
                // GateViolation::BasisViolation(e) adds "illegal state transition: ",
                // giving "illegal state transition: active --reject-->". A prefix here
                // would double up and break the describe_gate_rejection parser.
                //
                // Display tokens are lowercase English via RowState/RowVerb::Display
                // (same casing as the ARIA verb surface / RowVerb::token()).
                write!(f, "{s} --{v}-->")
            }
            Self::ViolatesInvariant(msg) => {
                write!(f, "safety invariant violation: {msg}")
            }
        }
    }
}
