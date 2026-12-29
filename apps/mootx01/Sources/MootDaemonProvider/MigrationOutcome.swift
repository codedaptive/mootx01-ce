/// Outcome of a successful run.
public enum MigrationOutcome: String, Sendable, Equatable {
    /// This run performed (or completed) the migration.
    case committed
    /// A committed receipt already covered this transaction — no-op.
    case alreadyCommitted = "already-committed"
}
