actor UnavailableCommunityDaemonConnector: CommunityDaemonConnecting {
    func connect() async -> CommunityDaemonConnection {
        CommunityDaemonConnection(state: .unavailable)
    }
}
