use super::ProposalConfidenceBucket;

impl ProposalConfidenceBucket {
    pub fn raw_value(self) -> i64 {
        self as i64
    }

    pub fn from_raw(v: i64) -> ProposalConfidenceBucket {
        match v {
            0 => ProposalConfidenceBucket::Null,
            8 => ProposalConfidenceBucket::Low,
            16 => ProposalConfidenceBucket::Medium,
            32 => ProposalConfidenceBucket::High,
            48 => ProposalConfidenceBucket::Verified,
            _ => ProposalConfidenceBucket::Null,
        }
    }
}
