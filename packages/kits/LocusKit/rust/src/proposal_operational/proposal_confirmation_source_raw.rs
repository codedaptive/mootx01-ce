use super::ProposalConfirmationSource;

impl ProposalConfirmationSource {
    pub fn raw_value(self) -> i64 {
        self as i64
    }

    /// Decode from a 6-bit slice. Returns `Human` for unrecognised raw
    /// values (raws 4–63 reserved).
    pub fn from_raw(v: i64) -> ProposalConfirmationSource {
        match v {
            0 => ProposalConfirmationSource::Human,
            1 => ProposalConfirmationSource::Agent,
            2 => ProposalConfirmationSource::AutomatedThreshold,
            3 => ProposalConfirmationSource::Actuator,
            _ => ProposalConfirmationSource::Human,
        }
    }
}
