/// A migration-grant fault. The grant reuses the lease's
/// fail-closed one-use discipline; the classifications mirror `LeaseFault`
/// deliberately so operators read one vocabulary.
public enum GrantFault: String, Sendable, Equatable {
    /// The envelope MAC did not verify under the challenge-derived key.
    case badMAC = "bad-mac"
    /// The grant is past its expiry (injected clock).
    case expired
    /// The grant identifier is already in the consumption journal.
    case consumed
    /// A binding field (provider instance, candidate class, challenge)
    /// disagrees with the outstanding challenge or this provider.
    case bindingMismatch = "binding-mismatch"
    /// The grant's credential generation is not exactly current.
    case staleGeneration = "stale-generation"
    /// The durable record cannot be decoded (wrong key set, oversize, or
    /// non-canonical spellings).
    case malformed
    /// The consumption journal cannot answer or record. Fail-closed: an
    /// unanswerable one-use question refuses, it never passes.
    case journalUnavailable = "journal-unavailable"
}
