// SynapseKitTestSupport+RecoveryFixtures.swift
//
// Shared resident recovery: recovery rows, windows and their helpers.

import Testing
import Foundation
import Synchronization
import EngramLib
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitSQLite
import PersistenceKitTestSupport
@testable import SynapseKit

// MARK: - Fixtures

let recoveryNow = Date(timeIntervalSince1970: 1_700_000_000)
let uniqueColumns = ["item_id", "vector_index", "model_id", "generation"]
let lateItem = "late"
let lateSeed = 9_500
let lateDeletedItem = "kept-2"
let baseRows = (0..<4).map { RecoveryRow(item: "kept-\($0)", seed: 1 + $0) }
/// A shadow build's rows: one shares a serving row's item key under the shadow generation.
let shadowRows = [RecoveryRow(item: "kept-1", seed: 40_000), RecoveryRow(item: "shadow-only", seed: 41_000)]

struct RecoveryRow: Sendable {
    let item: String
    let seed: Int
}

struct RecoveryRollback: Error {}

/// Deterministic binary engram per seed. Distinct seeds give distinct engrams.
func engram(seed: Int) -> Engram {
    let u = UInt64(bitPattern: Int64(seed)) &* 0x9E37_79B9_7F4A_7C15
    return Engram(blocks: u, u ^ 0xFFFF_0000_FFFF_0000, (u << 1) | 1, ~u)
}

/// The stored `payload` column for a seed's engram.
func payload(seed: Int) -> TypedValue {
    .blob(Data(VectorPayload(engram: engram(seed: seed)).bytes))
}

func inputs(_ rows: [RecoveryRow]) -> [VectorPayloadInput] {
    rows.map { row in
        VectorPayloadInput(
            itemID: row.item, vectorIndex: 0, payload: VectorPayload(engram: engram(seed: row.seed)),
            modelID: "minilm", modelVersion: "1.0.0", filedAt: recoveryNow)
    }
}

/// A nonbinary input at the item's logical position, carrying the case's payload.
func nonbinary(_ item: String, _ scenario: NonbinaryCase) -> VectorPayloadInput {
    VectorPayloadInput(
        itemID: item, vectorIndex: 0, payload: scenario.payload,
        modelID: "minilm", modelVersion: "1.0.0", filedAt: recoveryNow)
}

func seeds(_ rows: [RecoveryRow]) -> [String: Int] {
    Dictionary(rows.map { ($0.item, $0.seed) }, uniquingKeysWith: { _, new in new })
}

/// The window's rows: one replacement of a base row, then `count` new rows.
func windowBatch(_ count: Int) -> [RecoveryRow] {
    [RecoveryRow(item: "kept-0", seed: 5_000)] + (0..<count).map { RecoveryRow(item: "win-\($0)", seed: 1_000 + $0) }
}

/// Opens and publishes the base rows through a deferred window.
func publishBase(_ rig: Rig) async throws -> [String: Int] {
    try await rig.store.beginDeferredIndex()
    try await rig.store.addPayloads(inputs(baseRows))
    try await rig.store.publishResidentIndex()
    return seeds(baseRows)
}

/// Stages a window, then makes its publish fail with the sidecar removed. Checks
/// the failure, restores the sidecar, and returns the rows a correct retry serves.
func failWindow(_ rig: Rig, rows count: Int, base: [String: Int]) async throws -> [String: Int] {
    let rows = windowBatch(count)
    try await rig.store.beginDeferredIndex()
    try await rig.store.addPayloads(inputs(rows))
    try rig.breakSidecar()
    var failure: Error?
    do {
        try await rig.store.publishResidentIndex()
    } catch {
        failure = error
    }
    #expect(failure != nil, "a publish whose sidecar write fails must throw")
    try rig.mendSidecar()
    return base.merging(seeds(rows)) { _, new in new }
}

/// The served hits over every row. The limit covers any stale residue too.
func served(_ store: VectorStore) async throws -> [VectorMatch] {
    try await store.findNearest(probe: engram(seed: 0), modelID: "minilm", limit: 4_096)
}

/// Memory-only publication has no failing sidecar. A foreign rollback leaves
/// the same recovery obligation without inventing a synthetic storage failure.
func oweWindow(_ rig: Rig, scenario: StagingCase, base: [String: Int]) async throws -> [String: Int] {
    if scenario.sidecar { return try await failWindow(rig, rows: scenario.stagedRows, base: base) }
    let rows = windowBatch(scenario.stagedRows)
    try await rig.store.beginDeferredIndex()
    try await rig.store.addPayloads(inputs(rows))
    do {
        try await rig.storage.transaction(isolation: .serializable) { txn in
            try await rig.store.addPayloads(inputs([RecoveryRow(item: "rollback-residue", seed: 60_000)]), into: txn.rowStore)
            throw RecoveryRollback()
        }
    } catch is RecoveryRollback {
        return base.merging(seeds(rows)) { _, new in new }
    }
    throw SynapseKitError.storeUnavailable("rollback fixture unexpectedly committed")
}

/// Served rows are exactly `expected`, each once, and each answers its own engram at distance 0.
func expectServes(_ store: VectorStore, _ expected: [String: Int]) async throws {
    let ids = try await served(store).map(\.itemID)
    #expect(Set(ids) == Set(expected.keys), "served rows must be exactly the committed rows")
    #expect(ids.count == Set(ids).count, "no row may be served twice")
    for (item, seed) in expected.sorted(by: { $0.key < $1.key }) {
        let own = try await store.findNearest(probe: engram(seed: seed), modelID: "minilm", limit: 1)
        #expect(own.first?.itemID == item && own.first?.distance == 0, "\(item) must be served at its own engram")
    }
}
