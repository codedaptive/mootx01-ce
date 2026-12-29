/// Production composition for native macOS product features. It uses the same
/// authenticated daemon gates as Community, but admits the fixed provider
/// contract instead of issuing a Community contract tool call.
public enum FirstPartyDaemonConnections {
    public static func live(
        requiredProvider: FirstPartyProviderClientContract
    ) -> any CommunityDaemonConnecting {
        #if os(macOS)
        return CommunityDaemonConnections.liveConnector(
            requiredFirstPartyProvider: requiredProvider,
            verifiesCommunityContract: false,
            restrictsRecallToExportable: false
        )
        #else
        return UnavailableCommunityDaemonConnector()
        #endif
    }


    /// A separate authenticated session for the bearer LAN projection. The
    /// daemon narrows this session before it can execute any stable read.
    public static func liveLAN(
        requiredProvider: FirstPartyProviderClientContract
    ) -> any CommunityDaemonConnecting {
        #if os(macOS)
        return CommunityDaemonConnections.liveConnector(
            requiredFirstPartyProvider: requiredProvider,
            verifiesCommunityContract: false,
            restrictsRecallToExportable: true
        )
        #else
        return UnavailableCommunityDaemonConnector()
        #endif
    }
}
