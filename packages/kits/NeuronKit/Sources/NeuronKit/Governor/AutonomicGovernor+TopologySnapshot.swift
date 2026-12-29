// AutonomicGovernor+TopologySnapshot.swift
//
// The topology snapshot duty entries of `AutonomicGovernor` (AutonomicGovernor.swift).

import Foundation
import GeniusLocusKit
import LatticeLib
import LocusKit
import OSLog
import SubstrateTypes

extension AutonomicGovernor {
    // MARK: - Topology snapshot duty

    /// Compute the full topology snapshot and deliver it to the handler.
    ///
    /// This duty performs the full estate I/O:
    /// drawer/tunnel/KGFact reads, tombstone-instant resolution (audit-trail fallback),
    /// NeuronKit.graphTopology, and JSON encoding. The encoded bytes include a
    /// `generatedTs` field (ISO-8601 of `now`) so consumers can display staleness.
    ///
    /// The handler receives the estate UUID string, the generation instant, and the
    /// raw JSON bytes. In production the handler writes to `StatsStore` via closure
    /// injection in AriaResident (keeping AriaMCP and NeuronKit free of ObserverSink).
    ///
    /// Determinism: `now` is injected by the tick — never reads `Date()` here.
    ///
    /// - Parameters:
    ///   - kit:     The live GeniusLocusKit actor.
    ///   - handle:  The estate to snapshot.
    ///   - now:     The generation instant (injected by the governor tick).
    ///   - handler: Called once with (estateID, generatedAt, jsonBytes, fingerprint).
    public static func topologySnapshotDuty(
        kit: GeniusLocusKit,
        handle: EstateHandle,
        now: Date,
        previousFingerprint: String? = nil,
        previousSnapshot: Data? = nil,
        previousSnapshotLoader: (@Sendable () async -> Data?)? = nil,
        handler: @Sendable (String, Date, Data, String) async -> Void
    ) async throws -> TopologyInputsToken {
        try await topologySnapshotDuty(
            substrate: .estate(kit: kit, handle: handle), now: now,
            previousFingerprint: previousFingerprint,
            previousSnapshot: previousSnapshot,
            previousSnapshotLoader: previousSnapshotLoader,
            handler: handler)
    }

    static func topologySnapshotDuty(
        substrate: GovernorGraphSubstrate,
        now: Date,
        previousFingerprint: String? = nil,
        previousSnapshot: Data? = nil,
        previousSnapshotLoader: (@Sendable () async -> Data?)? = nil,
        handler: @Sendable (String, Date, Data, String) async -> Void
    ) async throws -> TopologyInputsToken {
        try await topologySnapshotDutyImpl(
            substrate: substrate, now: now,
            previousFingerprint: previousFingerprint,
            previousSnapshot: previousSnapshot,
            previousSnapshotLoader: previousSnapshotLoader,
            handler: handler).token
    }
}
