/// The verdict on one resolved bookmark.
public enum ResolutionVerdict: Sendable, Equatable {
    /// The resolution is accepted; `staleAccepted` records whether the
    /// bookmark reported stale (bound into the migration receipt as a
    /// first-class boolean).
    case accepted(staleAccepted: Bool)
    /// Terminal refusal. The consumed grant is burnt; a fresh attended grant
    /// is required.
    case refused(ResolutionRefusal)
}
