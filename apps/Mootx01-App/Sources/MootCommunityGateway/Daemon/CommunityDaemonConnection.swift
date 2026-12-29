/// One atomic observation of the resident daemon.
public struct CommunityDaemonConnection: Sendable {
    public let state: CommunityDaemonConnectionState
    public let caller: (any MootEstateCalling)?

    public init(
        state: CommunityDaemonConnectionState,
        caller: (any MootEstateCalling)? = nil
    ) {
        self.state = state
        self.caller = caller
    }
}
