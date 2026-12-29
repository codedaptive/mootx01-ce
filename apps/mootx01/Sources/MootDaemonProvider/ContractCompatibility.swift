/// Client/daemon contract compatibility of an observed provider.
public enum ContractCompatibility: String, Sendable, Equatable {
    case compatible
    /// Daemon newer than the client supports: left running; the app updates.
    case incompatibleNewer = "incompatible-newer"
    /// Daemon older than the client supports: replaced only via explicit
    /// approved handover.
    case incompatibleOlder = "incompatible-older"
}
