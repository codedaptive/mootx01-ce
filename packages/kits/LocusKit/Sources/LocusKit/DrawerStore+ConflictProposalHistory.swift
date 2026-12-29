// DrawerStore+ConflictProposalHistory.swift
//
// The prior proposals of a pair and the replay marker in their labels.

import Foundation
import CryptoKit
import MootProductIdentity
import OSLog
import IntellectusLib
import SubstrateKernel
import SubstrateLib
import SubstrateTypes
import PersistenceKit

extension DrawerStore {
    static func conflictProposalHistory(
        pair: [String], in txn: any StorageTransaction
    ) async throws -> [Tunnel] {
        let rows = try await txn.rowStore.query(
            table: "tunnels",
            where: .eq(Column(table: "tunnels", name: "kind_id"), .int(Int64(TunnelKind.contradicts.rawValue))),
            orderBy: [], limit: nil, offset: nil, columns: nil)
        // Include reverse and mixed-case endpoints, tombstones and foreign
        // labels: every decline on the canonical pair belongs to the policy.
        return try rows.map(Self.tunnelFromRow).filter { tunnel in
            guard let a = tunnel.sourceDrawerId, let b = tunnel.targetDrawerId else { return false }
            return [a.lowercased(), b.lowercased()].sorted() == pair
        }.sorted { a, b in
            let aTime = ISO8601.epochMilliseconds(from: a.filedAt)
            let bTime = ISO8601.epochMilliseconds(from: b.filedAt)
            return aTime == bTime ? a.id.utf8.lexicographicallyPrecedes(b.id.utf8) : aTime < bTime
        }
    }

    static func conflictProposalHistoryOutcome(
        _ request: AtomicConflictProposalRequest, history: [Tunnel]
    ) -> AtomicConflictProposalOutcome? {
        if let replay = history.first(where: {
            Self.proposalReplayIdentity(from: $0.label)?.utf8.elementsEqual(request.replayIdentity.utf8) == true
        }) {
            guard replay.tombstonedAt == nil else { return .settled }
            switch replay.lifecycle {
            case .active, .proposed: return .existing(replay)
            case .withdrawn, .superseded: return .settled
            }
        }
        if let live = history.first(where: { $0.tombstonedAt == nil && ($0.lifecycle == .active || $0.lifecycle == .proposed) }) {
            return .existing(live)
        }
        let withdrawals = history.compactMap { tunnel -> (tier: UInt8?, label: String)? in
            switch tunnel.lifecycle {
            case .withdrawn, .superseded: return (Self.rejectionTier(from: tunnel.label), tunnel.label)
            case .active, .proposed: return nil
            }
        }
        return request.declineSuppresses(request.tier, request.renewalIdentity, withdrawals) ? .settled : nil
    }

    static let proposalReplayMarker = " [locus-proposal:v1;replay="

    private static func proposalReplayIdentity(from label: String) -> String? {
        if let marker = label.range(of: proposalReplayMarker, options: .backwards) {
            // A malformed v1 trailer never falls back to a legacy token.
            guard label.hasSuffix("]") else { return nil }
            return Self.decodeReplayHex(label[marker.upperBound...].dropLast())
        }
        // The legacy form requires a separating ASCII space, not a bare or
        // glued identity. Its token is 8 bytes of "aria-v2:" plus 64 hex bytes.
        guard let space = label.lastIndex(of: " ") else { return nil }
        let token = label[label.index(after: space)...]
        guard token.hasPrefix("aria-v2:"), token.utf8.count == 72,
              token.dropFirst(8).utf8.allSatisfy({ (48...57).contains($0) || (97...102).contains($0) }) else {
            return nil
        }
        return String(token)
    }

    private static func decodeReplayHex(_ hex: Substring) -> String? {
        guard hex.utf8.count.isMultiple(of: 2),
              hex.utf8.allSatisfy({ (48...57).contains($0) || (97...102).contains($0) }) else { return nil }
        var bytes: [UInt8] = []
        var high: UInt8 = 0
        for (index, byte) in hex.utf8.enumerated() {
            let nibble = byte <= 57 ? byte - 48 : byte - 87
            if index.isMultiple(of: 2) { high = nibble << 4 }
            else { bytes.append(high | nibble) }
        }
        return String(bytes: bytes, encoding: .utf8)
    }

    private static func rejectionTier(from label: String) -> UInt8? {
        if label.hasPrefix("dcp: ") { return 1 }
        if label.hasPrefix("tier2:") { return 2 }
        if label.hasPrefix("tier3:") { return 3 }
        return nil
    }
}
