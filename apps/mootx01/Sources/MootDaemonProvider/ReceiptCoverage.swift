/// Receipt-lineage coverage of a candidate: whether a durable migration
/// receipt names this candidate as an already-migrated source, and whether
/// its recorded digest still matches the candidate's bytes.
public enum ReceiptCoverage: String, Sendable, Equatable {
    /// No receipt names this candidate.
    case none
    /// A committed receipt names it and the digest is unchanged — the
    /// retained source of a completed migration.
    case coveredUnchanged = "covered-unchanged"
    /// A committed receipt names it but the bytes have since changed — the
    /// source DIVERGED after migration.
    case coveredChanged = "covered-changed"
}
