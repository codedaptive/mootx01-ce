/// A default-estate migration fault. Classifications only — no case
/// carries a path, key, or bookmark byte.
public enum MigrationFault: String, Sendable, Equatable {
    /// An injected authority failed (or crash injection fired, in tests).
    case injectedFailure = "injected-failure"
    /// The durable receipt exists but cannot be read or fails its MAC.
    /// Fail-closed: an unreadable receipt refuses, it never resets.
    case receiptUnreadable = "receipt-unreadable"
    /// The staged receipt disagrees with this transaction's identity set.
    case receiptMismatch = "receipt-mismatch"
    /// A digest comparison failed (copy verification or resume re-verify).
    case digestMismatch = "digest-mismatch"
    /// The source or destination estate identity disagreed with the census.
    case identityMismatch = "identity-mismatch"
    /// The WAL was not provably empty after checkpoint(TRUNCATE).
    case walNotEmpty = "wal-not-empty"
    /// A migration step was requested out of order.
    case sequenceViolation = "sequence-violation"
    /// The escrow rules refused (never mint over ciphertext).
    case escrowRefused = "escrow-refused"
    /// The one-use grant material could not be removed (or was still present
    /// after removal) once the receipt committed. Opaque bookmark bytes
    /// outliving their single use is a containment failure, so the
    /// machine reports it instead of claiming a clean terminal state.
    case grantMaterialRetained = "grant-material-retained"
}
