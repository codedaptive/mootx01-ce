// AriaResident+InstallManagerTelemetry.swift
import Foundation
import MootProductIdentity
import AriaMCP
import CognitionKit
import LatticeLib
import FactExtractionKit
import GeniusLocusKit
import NeuronKit
import ObserverSink
import IntellectusLib
import OSLog
import Synchronization
import VaultKit

extension AriaResident {
    /// Install the manager-telemetry pipeline for the given store path, or return
    /// nil when `storePath` is nil/empty (telemetry off — and off is free).
    ///
    /// Opens the manager's stats store and hands it to `wireManagerTelemetry`,
    /// which reads the persisted monitoring flag, builds the resident `Observer`
    /// (a `RecentWindowSink` forwarding to a `PersistenceStatsSink`), installs it
    /// as the global Intellectus sink, drives the gate from the observer's enable
    /// decision (env `ARIA_MCP_OBSERVER` OR the persisted store flag), and emits
    /// one startup metric. Best-effort: a failed open or a failed flag read logs
    /// to stderr, installs nothing and returns nil (the store is closed) —
    /// telemetry must never affect the server.
    ///
    /// - Parameters:
    ///   - storePath: Stats-store file path; nil/empty → telemetry off.
    ///   - env:       Environment map (injectable for tests).
    public static func installManagerTelemetry(
        storePath: String?,
        env: [String: String] = ProcessInfo.processInfo.environment
    ) async -> TelemetryWiring? {
        guard let storePath, !storePath.isEmpty else { return nil }
        let store: StatsStore
        do {
            store = try StatsStore(url: URL(fileURLWithPath: storePath))
            try await store.open()
        } catch {
            Logging.stderr.log("AriaResident telemetry wiring skipped (error: \(error))")
            return nil
        }
        guard let wiring = await wireManagerTelemetry(store: store, storePath: storePath, env: env) else {
            await store.close()
            return nil
        }
        return wiring
    }

    /// Wire telemetry over an already opened store, or return nil when its
    /// monitoring flag cannot be read.
    ///
    /// The flag is read before anything is built or installed: a store whose
    /// flag cannot be read is not wired (SPEC §11.6), so on that failure no
    /// observer exists, the global Intellectus sink and gate are untouched, and
    /// the error is logged to stderr. The caller owns `store` and closes it on nil.
    ///
    /// - Parameters:
    ///   - store:     An opened stats store.
    ///   - storePath: The store's path, for the log line.
    ///   - env:       Environment map, read for the `ARIA_MCP_OBSERVER` opt-in.
    static func wireManagerTelemetry(
        store: StatsStore,
        storePath: String,
        env: [String: String]
    ) async -> TelemetryWiring? {
        let storeFlag: Bool
        do {
            storeFlag = try await store.isMonitoringEnabled()
        } catch {
            Logging.stderr.log("AriaResident telemetry wiring skipped (error: \(error))")
            return nil
        }
        let dropboxID = "mootx01-\(UUID().uuidString.prefix(8))"
        // The observer's window forwards to the durable persistence sink, so
        // a single installed sink both retains a bounded recent window AND
        // persists. The window is the in-process liveness proof; the store is
        // the durable record moot-mgr reads.
        let observer = Observer(forward: PersistenceStatsSink(store: store, dropboxID: dropboxID))
        observer.install()
        let enabled = Observer.shouldEnable(env: env, storeFlag: storeFlag)
        observer.setEnabled(enabled)
        Intellectus.report(.metric(
            name: "mootx01.start",
            value: 1.0,
            tags: ["dropbox": dropboxID],
            ts: Date().timeIntervalSince1970
        ))
        Logging.stderr.log("AriaResident observer wired (store: \(storePath), dropbox: \(dropboxID), window: \(observer.window.capacity), monitoring: \(enabled ? "on" : "off"))")
        return TelemetryWiring(store: store, observer: observer)
    }
}
