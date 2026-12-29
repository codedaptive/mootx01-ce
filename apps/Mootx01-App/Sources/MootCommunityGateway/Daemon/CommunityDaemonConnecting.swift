/// The only estate-attachment seam available to the Community UI.
///
/// Conforming values are actors so a reconnect cannot race another reconnect
/// and publish a caller for a superseded daemon instance.
public protocol CommunityDaemonConnecting: Actor, Sendable {
    func connect() async -> CommunityDaemonConnection
}
