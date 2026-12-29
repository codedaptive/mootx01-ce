import Foundation

/// One judge's verdict on one candidate. Rust twin:
/// `fact_extraction_kit::FactJudgment`.
public enum FactJudgment: Equatable, Sendable {
    /// The on-device judge's confidence in [0, 1] that the candidate is true;
    /// it becomes the stored fact's confidence and the estate's floor decides.
    case local(confidence: Double)
    /// Jev's probability in [0, 1] that the candidate is true and the cut of
    /// the candidate's template group: kept when `pTrue >= cut` (the floor
    /// does not apply to it), with `pTrue` as its confidence; dropped below.
    case jev(pTrue: Double, cut: Double)
    /// No judge decided: the parser's confidence stands.
    case unjudged
}
