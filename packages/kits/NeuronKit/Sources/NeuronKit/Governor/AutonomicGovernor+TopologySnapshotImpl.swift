// AutonomicGovernor+TopologySnapshotImpl.swift
// Over 150 lines: `topologySnapshotDutyImpl` is one function of about 180 lines, with the private helpers only it calls.
//
// The topology snapshot duty body of `AutonomicGovernor` (AutonomicGovernor+TopologySnapshot.swift), with its private timestamp and watermark helpers.

import Foundation
import GeniusLocusKit
import LatticeLib
import LocusKit
import OSLog
import SubstrateTypes

extension AutonomicGovernor {
    static func topologySnapshotDutyImpl(
        substrate: GovernorGraphSubstrate,
        now: Date,
        previousFingerprint: String? = nil,
        previousSnapshot: Data? = nil,
        previousSnapshotLoader: (@Sendable () async -> Data?)? = nil,
        lastInputsReadAt: Date? = nil,
        inputsReadWindowMs: Int? = nil,
        afterInputsLoaded: (@Sendable () async throws -> Void)? = nil,
        handler: @Sendable (String, Date, Data, String) async -> Void
    ) async throws -> TopologySnapshotDutyOutcome {
        let preLoadSig = try await "\(topologyWatermarkShape)|\(substrate.topologyChangeSignature())"
        if let previousFingerprint {
            let savedSig = try await substrate.meta(NeuronKitManifestKey.topologyCount)
            if savedSig == preLoadSig {
                return TopologySnapshotDutyOutcome(
                    token: TopologyInputsToken(unchangedFingerprint: previousFingerprint), inputsReadAt: nil)
            }
            if let inputsReadWindowMs, let lastInputsReadAt,
               now.timeIntervalSince(lastInputsReadAt) * 1000 < Double(inputsReadWindowMs) {
                return TopologySnapshotDutyOutcome(
                    token: TopologyInputsToken(unchangedFingerprint: previousFingerprint), inputsReadAt: nil)
            }
        }

        let allDrawerRows = try await substrate.allDrawers()
        let allTunnelRows = try await substrate.allTunnels()
        let kgFacts = try await substrate.recallKGFacts()
        let tree = try await substrate.estateNodeTree()
        try await afterInputsLoaded?()

        let token = TopologyInputsToken(drawers: allDrawerRows,
                                        tunnels: allTunnelRows,
                                        facts: kgFacts,
                                        tree: tree)
        if let previousFingerprint, token.fingerprint == previousFingerprint {
            try? await substrate.setMeta(NeuronKitManifestKey.topologyCount, preLoadSig)
            return TopologySnapshotDutyOutcome(token: token, inputsReadAt: now)
        }
        var projectionBaseline = previousSnapshot
        if projectionBaseline == nil {
            projectionBaseline = await previousSnapshotLoader?()
        }

        // Tombstone instant resolution: prefer decoded tombstonedAt; fall back to
        // the row's own sealed audit trail's last `tombstone` event for rows with no
        // decoded stamp. A state-only tombstone carries none, so its instant comes
        // from the audit trail.
        func resolveTombstoneInstant(_ d: Drawer) async throws -> Date? {
            if let at = d.tombstonedAt { return at }
            let events = try await substrate.auditTrail(d.id)
            guard let event = events.last(where: { $0.verb == RowVerb.tombstone.rawValue })
            else { return nil }
            return Date(timeIntervalSince1970: Double(event.hlc.physicalTime) / 1000.0)
        }

        var drawerInputs: [TopologyDrawerInput] = []
        drawerInputs.reserveCapacity(allDrawerRows.count)
        for d in allDrawerRows {
            let dead = d.isTopologyDead
            drawerInputs.append(TopologyDrawerInput(
                id: d.id, udcCode: d.udcCode,
                filedAt: d.filedAt, eventTime: d.eventTime,
                tombstoned: dead,
                tombstonedAt: dead ? try await resolveTombstoneInstant(d) : nil,
                sensitivity: TopologyWireSpelling.sensitivity(d.adjectiveSensitivityReadUp)))
        }
        let tunnelInputs = allTunnelRows.map { t in
            TopologyTunnelInput(sourceDrawerId: t.sourceDrawerId,
                                targetDrawerId: t.targetDrawerId,
                                filedAt: t.filedAt, tombstonedAt: t.tombstonedAt,
                                kind: TopologyWireSpelling.kind(t.kind),
                                lifecycle: TopologyWireSpelling.lifecycle(t.lifecycle),
                                strength: TopologyWireSpelling.strength(t.strength),
                                contested: t.isContested, retired: t.isRetired, endorsed: t.isEndorsed,
                                sensitivity: TopologyWireSpelling.sensitivity(TopologyWireSpelling.readUp(t)))
        }
        let factInputs = kgFacts.map { f in
            TopologyFactInput(subject: f.subject, sourceDrawerID: f.sourceDrawerID)
        }

        // Pass the estate UUID and the caller-supplied `now`: VizGraph analytics
        // rows carry these as their estate tag and timestamp, so both must be set.
        let topo = NeuronKit.graphTopology(drawers: drawerInputs,
                                           tunnels: tunnelInputs,
                                           facts: factInputs,
                                           estate: substrate.estateUUID.uuidString,
                                           now: now)
        let projection = TopologyProjector.project(topo, previousSnapshot: projectionBaseline)

        let containment = TopologyContainment(tree: tree, drawers: allDrawerRows)
        let nodes = topologySnapshotNodes(topo, projection: projection, drawers: allDrawerRows,
                                          facts: kgFacts, containment: containment)
        let edges = topo.edges.map { e in
            TopologySnapshotEdge(
                source: e.source, target: e.target,
                edgeType: e.edgeType == "lattice" ? "nmf_bond" : e.edgeType,
                weight: e.weight,
                decayedWeight: e.weight,  // no decay at this layer; mirrors weight
                createdTs: e.createdTs,
                tombstonedTs: e.tombstonedTs,
                kind: e.kind, lifecycle: e.lifecycle, strength: e.strength,
                contested: e.contested, retired: e.retired, endorsed: e.endorsed,
                sensitivity: e.sensitivity)
        }
        let rawCommunities = Dictionary(uniqueKeysWithValues: topo.communities.map { ($0.id, $0) })
        let communities = projection.communities.map { c in
            TopologySnapshotCommunity(
                id: c.rawID, size: c.size,
                dominantUdcCode: rawCommunities[c.rawID]?.dominantUdcCode ?? "",
                stableKey: c.stableKey, x: c.x, y: c.y, z: c.z,
                foldCount: c.foldCount, representativeIds: c.representativeIDs,
                classificationPurity: c.classificationPurity)
        }
        let folds = projection.folds.map { f in
            TopologySnapshotFold(
                stableKey: f.stableKey, communityKey: f.communityKey,
                size: f.size, dominantUdcCode: f.dominantUdcCode,
                x: f.x, y: f.y, z: f.z,
                representativeIds: f.representativeIDs)
        }
        let bridges = projection.bridges.map { b in
            TopologySnapshotBridge(
                level: b.level, sourceKey: b.sourceKey, targetKey: b.targetKey,
                edgeType: b.edgeType, weight: b.weight, edgeCount: b.edgeCount)
        }

        // ISO-8601 generatedTs stamped with the injected `now` — never calls Date() here.
        let generatedTs = topologyISO8601(now)
        let payload = TopologySnapshotPayload(
            nodes: nodes,
            edges: edges,
            structurePending: false,
            communities: communities,
            // Payload format version 4. MOOT_MGR_SPEC serves a snapshot below version 3 only as a full snapshot.
            topologyVersion: 4,
            coordinateFrameVersion: TopologyProjector.coordinateFrameVersion,
            folds: folds,
            bridges: bridges,
            wings: containment.wings,
            rooms: containment.rooms,
            chestGroups: containment.chestGroups,
            generatedTs: generatedTs)

        // Deterministic encoding: JSONEncoder with sorted keys so two identical estates
        // at the same `now` produce byte-identical payloads.
        let encoder = JSONEncoder()
        encoder.outputFormatting = [.sortedKeys]
        let body = try encoder.encode(payload)

        await handler(substrate.estateUUID.uuidString, now, body, token.fingerprint)
        try? await substrate.setMeta(NeuronKitManifestKey.topologyCount, preLoadSig)
        return TopologySnapshotDutyOutcome(token: token, inputsReadAt: now)
    }

    /// Format a Date as ISO-8601 UTC with millisecond precision.
    ///
    /// Matches the format used throughout the wire protocol
    /// ("yyyy-MM-dd'T'HH:mm:ss.SSS'Z'"). Injected `now` is the only clock
    /// source — never calls Date() here.
    private static func topologyISO8601(_ date: Date) -> String {
        // Initialised once via a lazy static let and never mutated after init,
        // so the shared DateFormatter is safe to read from any thread.
        topologyDateFormatter.string(from: date)
    }

    /// Prefix of the topology duty's stored watermark, naming the snapshot's
    /// shape. Bumping it forces one input load on every estate, even when no
    /// count moved; the snapshot is recomputed only when the inputs fingerprint
    /// also differs.
    private static let topologyWatermarkShape = "s3"

    private static let topologyDateFormatter: DateFormatter = {
        let f = DateFormatter()
        f.locale = Locale(identifier: "en_US_POSIX")
        f.timeZone = TimeZone(identifier: "UTC")!
        f.dateFormat = "yyyy-MM-dd'T'HH:mm:ss.SSS'Z'"
        return f
    }()
}
