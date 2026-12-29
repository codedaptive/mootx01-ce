/// What kind of write this proposal proposes. Per cookbook §2.4 bits
/// 0–5. Contiguous encoding: 9 used (raws 0..8), the rest reserved
/// within the 6-bit field.
///
/// Distinct from `genius-locus-kit`'s Brain-layer `ProposalKind` (the
/// routing-queue signal labels) — this is the substrate row's kind
/// axis from cookbook §2.4, a different vocabulary at a different
/// altitude.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i64)]
pub enum ProposalKind {
    NewTunnel = 0,
    MutateDrawer = 1,
    WithdrawDrawer = 2,
    NewKGFact = 3,
    AssociationPromotion = 4,
    MiningPatternAdjustment = 5,
    ActionProposal = 6,
    RecordObservation = 7,
    TierAdvisory = 8,
}
