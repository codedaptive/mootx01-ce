/// Terminal disposition of a failed run handled by `runExpectingFailure`.
public enum MigrationFailureDisposition: String, Sendable, Equatable {
    /// The canonical copy was quarantined (renamed aside).
    case quarantined
    /// Reserved: this migrator never produces this disposition.
    case rolledBack = "rolled-back"
    /// Operator recovery required. Source and backup retained.
    case recoveryRequired = "recovery-required"
}
