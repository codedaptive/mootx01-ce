// EstateAssociationRuleMiningTests.swift
//
// Integration tests for `EstateAssociationRuleMining`.
//
// Two surfaces under test:
//   1. `mineAssociationRules(estate:thresholds:)` — reads a registered
//      MatrixTier and delegates to the pairwise ARM engine.
//   2. `mineAprioriRules(estate:thresholds:)` — reads the estate's
//      audit log and delegates to the multi-antecedent Apriori engine.
//
// Both entry points are pure adapters: they shape inputs, delegate
// math to SubstrateML, and return results. These tests verify the
// adapter wiring, not the algorithm correctness (which is covered by
// SubstrateMLTests and the conformance vectors in
// docs/engineering/substrate_reference/test-harness/vectors/).

import Testing
import Foundation
import SubstrateML
import SubstrateTypes
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
@testable import GeniusLocusKit

// MARK: - Test-only actor extension

// Appends synthetic, mutate-shaped audit events to the estate's DURABLE
// audit log (`storage.auditLog`) — the store `auditLog(for:)` paginates
// and bridges for the miners. Audit data lives only in `_storagekit_audit`
// (the in-memory G-Set was removed; the durable table is the source), so
// fixtures must land there to be visible to mining.
//
// Event shape: verb "mutate", beforeBitmaps all-zero, afterBitmaps as
// given, and IDENTICAL before/after lattice anchors. `AuditBridge` then
// emits exactly one `.bitmap` UnifiedAuditEntry per CHANGED column and no
// anchor/Q-ID entries — full control of each row's attribute set.
// `RowAttributeView` turns every set bit at position p of a column value
// into one (column, p) attribute, and the alphabetical fieldPath
// vocabulary ("adjective" < "operational" < "provenance") yields field
// indices 0 / 1 / 2 respectively. So `adjective: 1 << v` produces exactly
// the item `Item(field: 0, value: v)`, and so on per column.
struct AuditFixtureRow {
    let rowID: UUID
    var adjective: Int64 = 0
    var operational: Int64 = 0
    var provenance: Int64 = 0
    let hlc: HLC
}

extension GeniusLocusKit {
    func injectAuditEvents(
        _ rows: [AuditFixtureRow],
        for handle: EstateHandle
    ) async throws {
        guard let storage = storages[handle] else {
            throw GeniusLocusKitError.estateNotOpen(estateUUID: handle.estateUUID)
        }
        // Same anchor before and after: the bridge emits latticeAnchor /
        // wikidataQID entries only when the anchor CHANGES, so a fixed
        // anchor keeps those paths out of the mining vocabulary.
        let anchor = LatticeAnchor(udcCode: 0, qidPointer: 0)
        for row in rows {
            try await storage.auditLog.append(AuditEvent(
                estateUuid: handle.estateUUID,
                rowId: row.rowID,
                hlc: row.hlc,
                verb: "mutate",
                beforeBitmaps: (adjective: 0, operational: 0, provenance: 0),
                afterBitmaps: (adjective: row.adjective,
                               operational: row.operational,
                               provenance: row.provenance),
                beforeLatticeAnchor: anchor,
                afterLatticeAnchor: anchor,
                actor: "test-fixture"
            ))
        }
    }
}

// MARK: - Suite

@Suite("EstateAssociationRuleMining")
struct EstateAssociationRuleMiningTests {

    // MARK: - Estate helpers

    func openEstate() async throws -> (GeniusLocusKit, EstateHandle) {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "owner-earm-tests")
        let config = EstateConfiguration(estateID: UUID(), backend: .inMemory)
        let storage = InMemoryStorage(configuration: config)
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: fixedReferenceTime)
        let handle = try await kit.open(storage: storage, owner: owner, now: fixedReferenceTime)
        return (kit, handle)
    }

    /// HLC factory: keeps test fixtures independent of wall time.
    func hlc(_ p: Int64, _ l: Int32 = 0) -> HLC {
        HLC(physicalTime: p, logicalCount: l, nodeID: 1)
    }
}
