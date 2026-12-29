/// Coarse confidence band for the fact. Per spec § 5.6. Scale-gapped
/// encoding with one near-zero cluster (`Unknown` / `Low` / `Medium`
/// at raws 0/1/2) and a gap before `High` (raw 4) and `Certain` (raw
/// 6); sentinels at raws 3, 5 are intentionally absent so a future
/// `VeryHigh` tier can slot between `High` and `Certain` without
/// renumbering.
///
/// Distinct from `provenance.rs::Confidence` — that axis describes
/// the *source* of a drawer, this axis describes the *extractor*'s
/// belief in the fact.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i64)]
pub enum KGConfidenceBand {
    Unknown = 0,
    Low = 1,
    Medium = 2,
    High = 4,
    Certain = 6,
}
