// GovernorGraphSubstrate.swift
//
// The estate reads and writes of the governor's static graph duties, beside `GovernorSubstrate` (GovernorSubstrate.swift).

import Foundation
import GeniusLocusKit
import LocusKit
import struct SubstrateTypes.AuditEvent

/// The estate inputs and outputs shared by the static graph duties. Closures
/// stay separate so the duty controls the signature/read/write ordering.
struct GovernorGraphSubstrate: Sendable {
    let estateUUID: UUID
    let meta: @Sendable (String) async throws -> String?
    let topologyChangeSignature: @Sendable () async throws -> String
    let registerGraphCache: @Sendable (GraphCentralityCache) async -> Void
    let allDrawers: @Sendable () async throws -> [Drawer]
    let allTunnels: @Sendable () async throws -> [Tunnel]
    let recallKGFacts: @Sendable () async throws -> [KGFact]
    let estateNodeTree: @Sendable () async throws -> EstateNodeTree
    let auditTrail: @Sendable (String) async throws -> [AuditEvent]
    let setMeta: @Sendable (String, String) async throws -> Void

    /// Binds the graph duties to the same handle-scoped GLK verbs used by their
    /// public entry points. Constructing the binding performs no reads.
    static func estate(kit: GeniusLocusKit, handle: EstateHandle) -> GovernorGraphSubstrate {
        GovernorGraphSubstrate(
            estateUUID: handle.estateUUID,
            meta: { key in try await kit.meta(in: handle, key: key) },
            topologyChangeSignature: { try await kit.topologyChangeSignature(for: handle) },
            registerGraphCache: { cache in await kit.registerGraphCache(cache, for: handle) },
            allDrawers: { try await kit.allDrawers(in: handle) },
            allTunnels: { try await kit.allTunnels(in: handle) },
            recallKGFacts: { try await kit.recallKGFactsBackground(handle) },
            estateNodeTree: { try await kit.estateNodeTree(in: handle) },
            auditTrail: { rowID in try await kit.auditTrail(in: handle, rowID: rowID) },
            setMeta: { key, value in try await kit.setMeta(in: handle, key: key, value: value) })
    }
}
