/// Production composition for the Community application's daemon-only route.
public enum CommunityDaemonConnections {
    /// Build the live connector from this process's signed entitlements.
    ///
    /// If the product is missing either entitlement, the returned connector is
    /// permanently unavailable. It never substitutes an embedded estate.
    public static func live() -> any CommunityDaemonConnecting {
        #if os(macOS)
        recovering(
            liveConnector(
                requiredFirstPartyProvider: .current,
                verifiesCommunityContract: true,
                restrictsRecallToExportable: false
            )
        )
        #else
        return UnavailableCommunityDaemonConnector()
        #endif
    }

    /// Keep the Community caller as a live authenticated lease rather than a
    /// snapshot of the daemon that happened to answer during application
    /// startup. A failed transport invalidates that lease and re-runs the full
    /// connector ceremony. Contract-declared reads retry once; mutations report
    /// an ambiguous result without replay and use the replacement on the next
    /// distinct action.
    public static func recovering(
        _ connector: any CommunityDaemonConnecting
    ) -> any CommunityDaemonConnecting {
        RecoveringCommunityDaemonConnector(connector: connector)
    }
}
