/// One estate in the daemon's hosted-estates listing.
public struct HostedEstate: Sendable, Equatable {
    /// The estate identifier as supplied by the daemon.
    public let estateUUID: String
    /// The estate's display name.
    public let estateName: String
    /// The estate kind reported by the daemon.
    public let kind: String
    /// The storage backend reported by the daemon.
    public let backend: String
    /// The estate's current mount state.
    public let mountState: HostedEstateMountState
    /// The estate's current duty state.
    public let dutyState: HostedEstateDutyState

    /// Create an estate from the six hosted-estates wire fields.
    public init(
        estateUUID: String,
        estateName: String,
        kind: String,
        backend: String,
        mountState: HostedEstateMountState,
        dutyState: HostedEstateDutyState
    ) {
        self.estateUUID = estateUUID
        self.estateName = estateName
        self.kind = kind
        self.backend = backend
        self.mountState = mountState
        self.dutyState = dutyState
    }
}
