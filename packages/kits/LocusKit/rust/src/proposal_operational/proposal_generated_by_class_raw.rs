use super::ProposalGeneratedByClass;

impl ProposalGeneratedByClass {
    pub fn raw_value(self) -> i64 {
        self as i64
    }

    /// Decode from a 6-bit slice. Returns `DreamingDaemon` for
    /// unrecognised raw values (raws 5–63 reserved).
    pub fn from_raw(v: i64) -> ProposalGeneratedByClass {
        match v {
            0 => ProposalGeneratedByClass::DreamingDaemon,
            1 => ProposalGeneratedByClass::McpAgent,
            2 => ProposalGeneratedByClass::FederationSync,
            3 => ProposalGeneratedByClass::Manual,
            4 => ProposalGeneratedByClass::TierAggregator,
            _ => ProposalGeneratedByClass::DreamingDaemon,
        }
    }
}
