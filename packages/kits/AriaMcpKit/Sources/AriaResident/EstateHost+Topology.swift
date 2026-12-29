// EstateHost+Topology.swift
import Foundation
import AriaMCP
import CognitionKit
import FactExtractionKit
import GeniusLocusKit
import LatticeLib
import NeuronKit
import ObserverSink
import Synchronization

extension EstateHost {
    /// The key the Swift host reads the topology snapshot and its fingerprint
    /// under: the uppercase hyphenated estate ID (`UUID.uuidString`), which is
    /// also what the Swift governor writes. Both governors write under this key,
    /// so the contract is uppercase in both ports. The store compares keys
    /// case-sensitively, so a row under another case is never read through this
    /// key.
    static func topologySnapshotKey(for estate: UUID) -> String {
        estate.uuidString
    }

    /// The reporter every StatsStore read site in this module defaults to: one
    /// stderr line per failed read.
    static let stderrReadFailureReport: StatsStoreReadFailureReport = { message in
        Logging.stderr.log(message)
    }

    /// Reads the requested estate key, defaulting to this estate's canonical key.
    /// A failed read is passed to `report` and the reader returns nil, which the
    /// HTTP server treats as "no snapshot".
    static func topologySnapshotReader(
        store: StatsStore, estate: UUID,
        report: @escaping StatsStoreReadFailureReport = EstateHost.stderrReadFailureReport
    ) -> @Sendable (String?) async -> Data? {
        let key = topologySnapshotKey(for: estate)
        return { @Sendable estateParam in
            let estateKey = estateParam ?? key
            do {
                return try await store.latestTopologySnapshot(estate: estateKey)
            } catch {
                report("AriaResident topology snapshot read failed: \(error)")
                return nil
            }
        }
    }

    /// The governor's one-shot fingerprint loader for `estate`. The governor's
    /// closure type is non-throwing, so a failed read is passed to `report` and
    /// the loader returns nil: the governor then recomputes the topology rather
    /// than skipping it.
    static func topologyFingerprintLoader(
        store: StatsStore, estate: UUID,
        report: @escaping StatsStoreReadFailureReport = EstateHost.stderrReadFailureReport
    ) -> @Sendable () async -> String? {
        let key = topologySnapshotKey(for: estate)
        return { @Sendable in
            do {
                return try await store.loadTopologyFingerprint(estate: key)
            } catch {
                report("AriaResident topology fingerprint read failed: \(error)")
                return nil
            }
        }
    }

    /// The governor's snapshot loader for `estate`. The governor's closure type
    /// is non-throwing, so a failed read is passed to `report` and the loader
    /// returns nil, as when no snapshot has been written.
    static func topologySnapshotLoader(
        store: StatsStore, estate: UUID,
        report: @escaping StatsStoreReadFailureReport = EstateHost.stderrReadFailureReport
    ) -> @Sendable () async -> Data? {
        let key = topologySnapshotKey(for: estate)
        return { @Sendable in
            do {
                return try await store.latestTopologySnapshot(estate: key)
            } catch {
                report("AriaResident topology snapshot load failed: \(error)")
                return nil
            }
        }
    }

    /// The topology duty's monitoring gate: the live store flag, read at each
    /// due cadence. A failed read is passed to `report` and the gate returns
    /// true (fail open, SPEC §12.2), so a store error does not freeze topology.
    static func topologyGate(
        store: StatsStore,
        report: @escaping StatsStoreReadFailureReport = EstateHost.stderrReadFailureReport
    ) -> @Sendable () async -> Bool {
        return { @Sendable in
            do {
                return try await store.isMonitoringEnabled()
            } catch {
                report("AriaResident topology monitoring-gate read failed: \(error)")
                return true
            }
        }
    }
}
