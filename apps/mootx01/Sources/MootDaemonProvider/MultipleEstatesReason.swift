/// Why a census landed in the hard stop.
public enum MultipleEstatesReason: String, Sendable, Equatable {
    /// Two or more nonempty candidates with different identities or content.
    case multipleDistinctCandidates = "multiple-distinct-candidates"
    /// A nonempty candidate whose identity cannot be verified (including an
    /// unquiesced live WAL). Unverifiable never elects.
    case unverifiableCandidate = "unverifiable-candidate"
    /// A receipt-covered source whose bytes changed after migration.
    case divergedFromReceipt = "diverged-from-receipt"
}
