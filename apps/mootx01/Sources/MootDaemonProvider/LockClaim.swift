import Foundation

/// One observed claim on the exclusive provider lock.
public struct LockClaim: Sendable, Equatable {
    /// Which artifact claims the lock.
    public let kind: ProviderKind
    /// The claimant's instance identity.
    public let instance: UUID
    /// The estate the claimant reports owning.
    public let estate: UUID
    /// The claimant's binary version.
    public let version: String
    /// Whether the claimant authenticated (descriptor MAC + handshake).
    public let authentication: AuthenticationObservation
    /// Contract compatibility with this client.
    public let compatibility: ContractCompatibility
    /// Whether the claimant's process is live.
    public let liveness: ProcessLiveness

    public init(
        kind: ProviderKind, instance: UUID, estate: UUID, version: String,
        authentication: AuthenticationObservation,
        compatibility: ContractCompatibility,
        liveness: ProcessLiveness
    ) {
        self.kind = kind
        self.instance = instance
        self.estate = estate
        self.version = version
        self.authentication = authentication
        self.compatibility = compatibility
        self.liveness = liveness
    }
}
