/// The five census dispositions. Exhaustive; the judge has no
/// default clause.
public enum CensusDisposition: Sendable, Equatable {
    /// No estate anywhere. Canonical creation is allowed only after provider
    /// lock + credential readiness — a later act, not part of the census.
    case noneFound
    /// Exactly one identity-verified, quiesced candidate.
    case exactlyOneValid(EstateCandidateClass)
    /// Canonical exists and every nonempty legacy candidate is the unchanged
    /// receipt-covered retained source (or there are none).
    case alreadyConverged
    /// Byte-identical, checkpointed, same-UUID duplicates. REPORT — delete
    /// none, elect none automatically.
    case byteIdenticalDuplicates(reported: [EstateCandidateClass])
    /// Human authority required. Never auto-chosen, never silently resolved.
    case multipleEstatesHardStop(MultipleEstatesReason)

    /// The stable wire encoding (self-report surface; the CLI census mode and
    /// the UI key off these spellings).
    public var wireEncoding: String {
        switch self {
        case .noneFound: return "none-found"
        case .exactlyOneValid: return "one-valid"
        case .alreadyConverged: return "already-converged"
        case .byteIdenticalDuplicates: return "byte-identical-duplicates"
        case .multipleEstatesHardStop: return "multiple-estates-hard-stop"
        }
    }

    /// Every wire encoding, in fixed order — part of the canonical
    /// self-report digest.
    public static let allWireEncodings: [String] = [
        "none-found", "one-valid", "already-converged",
        "byte-identical-duplicates", "multiple-estates-hard-stop",
    ]
}
