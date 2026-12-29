use super::ReclaimRefusal;

/// Whether a catalog estate holds only the product's seeded charters.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CandidateProof {
    /// Every item in the estate is seeded.
    SeededOnly,
    /// The estate holds something else, or could not be read.
    Refused(ReclaimRefusal),
}
