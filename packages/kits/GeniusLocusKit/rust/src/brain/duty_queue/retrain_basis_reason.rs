/// Why a basis retrain is queued: `CensusDebt` retrains only while the duty census owes one;
/// `VocabularyDrift` always retrains.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RetrainBasisReason {
    CensusDebt,
    VocabularyDrift,
}
