// DrawerStore+FileAtomicConflictProposals.swift
//
// Serializable filing of contradiction proposals, one or a batch.

import Foundation
import CryptoKit
import MootProductIdentity
import OSLog
import IntellectusLib
import SubstrateKernel
import SubstrateLib
import SubstrateTypes
import PersistenceKit

// A stale value must throw inside the transaction to roll back earlier requests.
// Catch only this private type outside it so storage and observer errors propagate
// rather than becoming stale (LOCUSKIT_SPEC § 5).
private struct ConflictProposalBatchStale: Error {
    let index: Int
}

extension DrawerStore {
    /// Revalidate and file requests in input order inside one serializable
    /// source transaction (LOCUSKIT_SPEC § 5). The first stale request rolls
    /// back every write and stops evaluation; storage, decode and observer
    /// errors propagate. Empty input opens no transaction or observer session.
    /// Created edges and the observer finish share `now`. Telemetry is emitted
    /// once per created edge, after commit, in epoch seconds at that clock (§ 10).
    public func fileAtomicConflictProposals(
        _ requests: [AtomicConflictProposalRequest], now: Date
    ) async throws -> AtomicConflictProposalBatchOutcome {
        guard !requests.isEmpty else { return .filed([]) }
        _ = try AtomicConflictProposalRequest.epochMilliseconds(now)
        let estateTag = estateUuid.uuidString
        let outcomes: [FiledConflictProposalOutcome]
        do {
            outcomes = try await sourceTransaction(isolation: .serializable, now: now) { txn in
                var filed: [FiledConflictProposalOutcome] = []
                for (index, request) in requests.enumerated() {
                    switch try await Self.fileConflictProposal(request, now: now, in: txn) {
                    case .created(let tunnel): filed.append(.created(tunnel))
                    case .existing(let tunnel): filed.append(.existing(tunnel))
                    case .settled: filed.append(.settled)
                    case .stale: throw ConflictProposalBatchStale(index: index)
                    }
                }
                return filed
            }
        } catch let stale as ConflictProposalBatchStale {
            return .stale(index: stale.index)
        }
        for outcome in outcomes {
            if case .created = outcome {
                emitTunnelAdd(now: now.timeIntervalSince1970, estateTag: estateTag)
            }
        }
        return .filed(outcomes)
    }

    private static func fileConflictProposal(
        _ request: AtomicConflictProposalRequest, now: Date,
        in txn: any StorageTransaction
    ) async throws -> AtomicConflictProposalOutcome {
        guard !request.replayIdentity.isEmpty, !request.renewalIdentity.isEmpty else {
            throw LocusKitError.invalidContent("conflict proposal replay and renewal identities must not be empty")
        }
        let drawerRows = try await txn.rowStore.query(
            table: "drawers",
            where: .idIn(Column(table: "drawers", name: "id"), [
                request.sourceDrawerID, request.targetDrawerID,
            ]), orderBy: [], limit: nil, offset: nil, columns: nil)
        guard let sourceRow = LocusID.preferredRow(drawerRows, id: request.sourceDrawerID),
              let targetRow = LocusID.preferredRow(drawerRows, id: request.targetDrawerID) else { return .stale }
        let source = try Self.drawerFromRow(sourceRow)
        let target = try Self.drawerFromRow(targetRow)
        let digests = try AtomicConflictProposalRequest.digests(
            source: source, target: target, tier: request.tier, renewalIdentity: request.renewalIdentity)
        // The hunt's canonical pair is independent of selection orientation;
        // the digests keep both drawers' stored spelling and orientation.
        let ordered = [source.id.lowercased(), target.id.lowercased()].sorted()
        guard request.pairKey == "\(ordered[0])||\(ordered[1])",
              digests.sourceDigest == request.sourceDigest,
              digests.evidenceDigest == request.evidenceDigest,
              let sourceEndpoint = try await Self.conflictProposalEndpoint(for: source, in: txn),
              let targetEndpoint = try await Self.conflictProposalEndpoint(for: target, in: txn) else {
            return .stale
        }

        if let outcome = Self.conflictProposalHistoryOutcome(
            request, history: try await Self.conflictProposalHistory(pair: ordered, in: txn)) {
            return outcome
        }

        var bitmap = BitField.writeField(Int64(TunnelOriginClass.derived.rawValue), into: 0, shift: 6, width: 3)
        bitmap = BitField.writeField(Int64(TunnelLifecycle.proposed.rawValue), into: bitmap, shift: 3, width: 3)
        // The endpoints' tier is stamped by `stampedTunnel`, read through
        // this transaction's rows.
        let tunnel = try await Self.stampedTunnel(Tunnel(
            id: UUID().uuidString, sourceWing: sourceEndpoint.wing, sourceRoom: sourceEndpoint.room,
            sourceDrawerId: source.id, targetWing: targetEndpoint.wing, targetRoom: targetEndpoint.room,
            targetDrawerId: target.id,
            label: request.label + Self.proposalReplayMarker
                + request.replayIdentity.utf8.map { String(format: "%02x", $0) }.joined() + "]",
            kind: .contradicts, operationalBitmap: bitmap, addedBy: "aria-v2-contradiction",
            filedAt: now), rows: txn.rowStore)
        _ = try await txn.rowStore.insert(table: "tunnels", values: Self.tunnelValues(tunnel))
        return .created(tunnel)
    }

    private static func conflictProposalEndpoint(
        for drawer: Drawer, in txn: any StorageTransaction
    ) async throws -> (wing: String, room: String)? {
        guard drawer.tombstonedAt == nil,
              let state = State(rawValue: Int(BitField.extractField(drawer.adjectiveBitmap, shift: 0, width: 6))),
              state.isClusterA,
              // Off-tier sensitivities make evidence stale, not a declared tier.
              AdjectiveSensitivity(rawValue: Int(BitField.extractField(drawer.adjectiveBitmap, shift: 6, width: 6))) != nil else {
            return nil
        }
        return try await Self.activeEndpoint(for: drawer, in: txn)
    }
}
