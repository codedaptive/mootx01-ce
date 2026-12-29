// KGFactAuditGateTests.swift
//
// Gate: `DrawerStore.withdrawKGFact` routes through `AuditGate.admit`
// (verb `.retract`, active → withdrawn) and writes a sealed audit row.
//
// Four cases, exercising the two key derivation branches and the two
// lattice-anchor branches. Cases 1 and 3 run on both InMemory and SQLite
// backends (persistence parity); Cases 2 and 4 run on InMemory (the code
// path under test is backend-agnostic).
//
//  Case 1 (InMemory + SQLite): NON-UUID id, ANCHORED — exercises the SHA-256
//    branch of deterministicRowKey and the udcQid lattice-anchor branch.
//    UUID(uuidString:) returning nil is asserted in the test body so a reader
//    can see the SHA-256 branch is the one under test. Fails if either branch
//    regresses.
//
//  Case 2 (InMemory): UUID id — exercises the UUID passthrough branch of
//    deterministicRowKey. rowId must equal the original UUID unchanged.
//
//  Case 3 (InMemory + SQLite): UNANCHORED — empty sourceDrawerID produces a
//    null anchor; both halves must be 0.
//
//  Case 4 (InMemory): Anchor drawer absent — sourceDrawerID names a drawer
//    not in the estate; retirement must succeed with a null anchor rather
//    than throwing.
//
//  Validation (InMemory): empty changedBy is rejected by the input guard.
//
// This file holds the suite's constants and helpers; the cases are in the
// KGFactAuditGateTests+<Case>.swift files beside it.
import Foundation
import PersistenceKit
import PersistenceKitInMemory
import SubstrateTypes
import Testing
@testable import LocusKit

/// Gate tests proving `DrawerStore.withdrawKGFact` emits a correctly keyed
/// and correctly populated audit row on both backends, with discrimination
/// proofs for the SHA-256 row-key branch, the udcQid anchor branch, the
/// null-anchor branch, and the absent-drawer fallback.
@Suite("KGFactAuditGateTests", .scratchDirectory)
struct KGFactAuditGateTests {

    // MARK: - Constants

    let actor    = "kgfact-audit-gate-test"
    let reason   = "gate-test-retirement"
    let filedAt  = Date(timeIntervalSince1970: 1_700_000_000)
    let now      = Date(timeIntervalSince1970: 1_700_000_100)

    // Non-UUID fact id for Case 1 — exercises the SHA-256 branch of
    // deterministicRowKey. Must not parse as UUID (asserted in each test).
    let nonUUIDFactID = "fact-not-a-uuid-2"

    // UDC and QID for the source drawer in Cases 1 and 4.
    let drawerUDC = "gate-test-udc-001"
    let drawerQID = "Q99999"

    // MARK: - Helpers

    func makeInMemoryStore() async throws -> DrawerStore {
        let config = EstateConfiguration(estateID: UUID(), backend: .inMemory)
        let storage = InMemoryStorage(configuration: config)
        return try await DrawerStore(storage: storage, now: filedAt)
    }

    private func makeTempURL() -> URL {
        TestScratch.directory
            .appendingPathComponent("locuskit-kgfact-audit-gate-\(UUID().uuidString).sqlite")
    }

    func makeSQLiteStore() async throws -> (DrawerStore, URL) {
        let url = makeTempURL()
        let store = try await DrawerStore(storage: TestStorage.sqlite(url), now: filedAt)
        return (store, url)
    }

    /// Insert an anchored source drawer (udcCode + wikidataQID) into the store.
    /// Returns the drawer's id so the caller can use it as sourceDrawerID on a fact.
    func insertAnchoredDrawer(
        id: String = UUID().uuidString,
        into store: DrawerStore
    ) async throws -> String {
        let drawer = Drawer(
            id: id,
            content: "anchor drawer content",
            parentNodeId: "test-parent",
            addedBy: "gate-test",
            filedAt: filedAt,
            embeddingModelID: "test-model-v1",
            udcCode: drawerUDC,
            wikidataQID: drawerQID
        )
        try await store.addDrawer(drawer, now: filedAt)
        return id
    }
}
