/// The result of refreshing an estate's manifest at the current schema and format.
public enum ManifestRefreshOutcome: Sendable, Equatable {
    /// The manifest was written.
    case written
    /// The manifest already matched; nothing was written.
    case alreadyMatched
    /// Encryption is pending and there is no declaration to keep; nothing was written.
    case pending
}
