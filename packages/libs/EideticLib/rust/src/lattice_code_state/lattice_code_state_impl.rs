use super::LatticeCodeState;

impl LatticeCodeState {
    /// The original input string, regardless of state. Lets storage
    /// layers round-trip the value without unpacking.
    pub fn raw_code(&self) -> &str {
        match self {
            LatticeCodeState::Malformed(c) => c,
            LatticeCodeState::Known(c) => c,
            LatticeCodeState::Pending(c) => c,
        }
    }

    /// True when the code passed the grammar check. False only for `Malformed`.
    pub fn is_well_formed(&self) -> bool {
        !matches!(self, LatticeCodeState::Malformed(_))
    }
}
