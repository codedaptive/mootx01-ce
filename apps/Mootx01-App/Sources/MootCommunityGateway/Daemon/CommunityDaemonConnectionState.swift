/// The daemon states the Community application is allowed to present.
///
/// This is deliberately narrower than process or storage state. The app learns
/// whether it may call the resident daemon and which estate that daemon proved
/// it owns; it never learns an estate path, database handle, or key.
public enum CommunityDaemonConnectionState: Sendable, Equatable {
    case unavailable
    case starting
    case shuttingDown
    case migrating
    case recovering
    case blocked(reason: String)
    case ready(EstateIdentity)
    case incompatible
    case authenticationFailed
    case handshakeFailed
    case updateDaemonRequired(found: SemanticVersion, minimum: SemanticVersion)
    case updateAppRequired(found: SemanticVersion, maximumExclusive: SemanticVersion)
}
