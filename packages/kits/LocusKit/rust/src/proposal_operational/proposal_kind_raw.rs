use super::ProposalKind;

impl ProposalKind {
    pub fn raw_value(self) -> i64 {
        self as i64
    }

    /// Decode from a 6-bit slice. Returns `NewTunnel` for unrecognised
    /// raw values (raws 9–63 reserved).
    pub fn from_raw(v: i64) -> ProposalKind {
        match v {
            0 => ProposalKind::NewTunnel,
            1 => ProposalKind::MutateDrawer,
            2 => ProposalKind::WithdrawDrawer,
            3 => ProposalKind::NewKGFact,
            4 => ProposalKind::AssociationPromotion,
            5 => ProposalKind::MiningPatternAdjustment,
            6 => ProposalKind::ActionProposal,
            7 => ProposalKind::RecordObservation,
            8 => ProposalKind::TierAdvisory,
            _ => ProposalKind::NewTunnel,
        }
    }
}
