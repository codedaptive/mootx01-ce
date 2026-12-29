/// A handover-lease fault.
public enum LeaseFault: String, Sendable, Equatable {
    /// The lease MAC did not verify.
    case badMAC = "bad-mac"
    /// The lease is past its expiry.
    case expired
    /// The lease identifier is already in the consumption journal.
    case consumed
    /// A binding field (identity, instance, estate, schema) disagrees with the
    /// consumer.
    case bindingMismatch = "binding-mismatch"
    /// The lease's generations are stale against the durable store.
    case staleGeneration = "stale-generation"
    /// The record cannot be decoded.
    case malformed
    /// The consumption journal cannot answer or record. Fail-closed: an
    /// unanswerable one-use question refuses, it never passes.
    case journalUnavailable = "journal-unavailable"
}
