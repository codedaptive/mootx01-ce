/// Why a basis retrain is queued: `censusDebt` retrains only while the duty census owes one;
/// `vocabularyDrift` always retrains.
public enum RetrainBasisReason: Sendable, Equatable {
    case censusDebt, vocabularyDrift
}
