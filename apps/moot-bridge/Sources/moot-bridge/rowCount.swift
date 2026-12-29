import ObserverSink

/// Rows the stats store holds for the bridge's dropbox. Zero when it holds none.
func rowCount(in store: StatsStore) async throws -> Int {
    try await store.queryMetricAggregatesByDropbox(forDropboxIDs: [BridgeStatsLayout.dropboxID])
        .first?.metricCount ?? 0
}
