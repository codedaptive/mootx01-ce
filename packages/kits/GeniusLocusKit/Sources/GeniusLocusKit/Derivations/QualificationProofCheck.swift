/// What the receiver's qualification proof check concludes about a fact
/// result's exclusion reason (`GeniusLocusKit.validateQualificationProof`).
enum QualificationProofCheck: Sendable, Equatable {
    /// Every cited receipt is accepted here and matches the reason.
    case valid
    /// The reason is well formed and nothing present contradicts it, but at
    /// least one cited receipt is not accepted here yet.
    case waiting
    /// The reason, or a receipt it cites, fails a check.
    case refused
}
