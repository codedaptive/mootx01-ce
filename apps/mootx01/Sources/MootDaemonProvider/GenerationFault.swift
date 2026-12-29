/// A violated durable-generation invariant.
public enum GenerationFault: String, Sendable, Equatable {
    /// A stored counter would move backwards.
    case rollback
    /// A counter is at `UInt64.max` and cannot advance.
    case overflow
    /// The durable record is present but fails its integrity check.
    case torn
    /// The caller's expected generations disagree with the stored record.
    case mismatch
    /// The record exists but cannot be read. Fail-closed: an unreadable
    /// monotonic record refuses, it never resets.
    case unreadable
}
