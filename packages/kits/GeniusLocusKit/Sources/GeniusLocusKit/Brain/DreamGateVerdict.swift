// The dream sink's gate decision for one candidate (R-284).

/// Whether a candidate passed the § 12.5 gate (confidence, co-recall count,
/// duplicate check) in the dreaming daemon. Only `.passed` is written.
public enum DreamGateVerdict: Sendable, Equatable {
    case passed
    case notPassed
}
