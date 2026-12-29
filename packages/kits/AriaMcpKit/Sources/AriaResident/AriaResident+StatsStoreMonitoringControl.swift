// AriaResident+StatsStoreMonitoringControl.swift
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
    // MARK: - MonitoringControl concrete implementation

    /// Concrete `MonitoringControl` backed by the resident `StatsStore`.
    /// Defined here because `AriaResident` imports both `AriaMCP` (for the protocol)
    /// and `ObserverSink` (for `StatsStore`) — the only module that can. Internal,
    /// so it stays off the public API surface. `read()` returns nil when the
    /// store read fails (the protocol's "unavailable") and passes the failure to
    /// `report`, which logs to stderr unless a test injects another reporter.
    struct StatsStoreMonitoringControl: MonitoringControl {
        let store: StatsStore
        let report: StatsStoreReadFailureReport

        /// Wraps `store`; failed reads go to `report` (stderr by default).
        init(
            store: StatsStore,
            report: @escaping StatsStoreReadFailureReport = EstateHost.stderrReadFailureReport
        ) {
            self.store = store
            self.report = report
        }

        func read() async -> Bool? {
            do {
                return try await store.isMonitoringEnabled()
            } catch {
                report("AriaResident MonitoringControl read failed: \(error)")
                return nil
            }
        }

        func set(_ enabled: Bool) async {
            do {
                try await store.setMonitoringEnabled(enabled)
            } catch {
                Logging.stderr.log("AriaResident MonitoringControl set failed: \(error)")
            }
        }
    }
}
