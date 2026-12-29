import Foundation
import IntellectusLib
import ObserverSink

/// Opens the ObserverSink stats store at `path`, installs a `PersistenceStatsSink`
/// into IntellectusLib, and enables monitoring (both the IntellectusLib gate and
/// the store's flag row) so emitted samples land. Returns the opened store so the
/// caller can close it after the run. The dropbox id identifies the bridge's rows.
func installStatsStore(at path: String) async throws -> StatsStore {
    let store = try StatsStore(url: URL(fileURLWithPath: path))
    try await store.open()
    // The bridge is the producer here, so it turns the store flag on for the
    // duration of its own run. In the manager pipeline the manager owns this
    // flag; for a standalone bridge run the tool enables it itself.
    try await store.setMonitoringEnabled(true)
    let sink = PersistenceStatsSink(store: store, dropboxID: BridgeStatsLayout.dropboxID)
    Intellectus.install(sink: sink)
    Intellectus.setEnabled(true)
    return store
}
