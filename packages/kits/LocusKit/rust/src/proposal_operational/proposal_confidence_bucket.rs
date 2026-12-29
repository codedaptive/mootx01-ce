/// Coarse confidence bucket for the proposal. Per cookbook §2.4 bits
/// 24–29. Scale-gapped encoding (raws 0/8/16/32/48) so future
/// intermediate buckets can slot in without disturbing existing
/// equality or ordering masks; every other raw is an intentional
/// sentinel that falls back to `Null`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i64)]
pub enum ProposalConfidenceBucket {
    Null = 0,
    Low = 8,
    Medium = 16,
    High = 32,
    Verified = 48,
}
