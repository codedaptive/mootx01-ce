/// The terminal disposition of a failed handover.
public enum HandoverFailureDisposition: String, Sendable, Equatable {
    /// The source configuration was restored (step 8a).
    case rolledBack = "rolled-back"
    /// No compatible rollback exists; operator recovery required (step 8b).
    case recoveryRequired = "recovery-required"
}
