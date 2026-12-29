/// Outcome of a shutdown descriptor removal.
public enum DescriptorRemovalOutcome: String, Sendable, Equatable {
    /// The published record matched this provider's instance and generation
    /// and was removed.
    case removedOwn = "removed-own"
    /// A record exists but is NOT this provider's — left untouched.
    case leftForeign = "left-foreign"
    /// No record exists.
    case absent
}
