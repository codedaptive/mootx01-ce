// SynapseKitTestSupport+ShadowHelpers.swift
//
// Shadow mutation transaction: storage, input, error and wait helpers.

import Testing
import Foundation
import Synchronization
import EngramLib
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitSQLite
import PersistenceKitTestSupport
@testable import SynapseKit

// MARK: - Helpers

func plainStorage(_ backend: ShadowMutationBackend) throws -> any Storage {
    switch backend {
    case .sqlite: return try makeScratchStorage()
    case .inMemory: return InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
    }
}

/// Tapped storage with the vector, claims and caller schemas, and the
/// caller's token at 0.
func openTap(_ backend: ShadowMutationBackend) async throws -> TapStorage {
    try await prepare(TapStorage(backing: try plainStorage(backend)))
}

func prepare(_ tap: TapStorage) async throws -> TapStorage {
    try await tap.open(schema: VectorStore.schemaDeclaration)
    try await tap.migrate(to: VectorRepresentationClaims.schemaDeclaration)
    try await tap.migrate(to: Fixture.callerSchema)
    try await tap.backing.rowStore.upsert(
        table: "caller_tokens", values: ["name": .text("corpus"), "value": .int(0)], conflictColumns: ["name"])
    return tap
}

func sqliteStorage(at url: URL) throws -> any Storage {
    try SQLiteStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .sqlite(url: url, busyTimeout: 5.0)))
}

func unitVector(_ seed: UInt64) -> [Float] {
    var rng = SplitMix64SS(state: seed)
    let raw = (0..<8).map { _ in rng.nextFloat() + 0.01 }
    let norm = raw.reduce(Float(0)) { $0 + $1 * $1 }.squareRoot()
    return raw.map { $0 / norm }
}

func engramFor(_ seed: UInt64) -> Engram {
    var rng = SplitMix64SS(state: seed)
    return Engram(blocks: rng.next(), rng.next(), rng.next(), rng.next())
}

func floatInput(_ item: String, _ model: String = Fixture.model, seed: UInt64) -> VectorPayloadInput {
    VectorPayloadInput(itemID: item, vectorIndex: 0, payload: VectorPayload(floats: unitVector(seed)),
                       modelID: model, modelVersion: "1", filedAt: Fixture.now)
}

func binaryInput(_ item: String, _ model: String, seed: UInt64) -> VectorPayloadInput {
    VectorPayloadInput(itemID: item, vectorIndex: 0, payload: VectorPayload(engram: engramFor(seed)),
                       modelID: model, modelVersion: "1", filedAt: Fixture.now)
}

func addOrdinary(_ store: VectorStore, _ item: String, _ model: String = Fixture.model, seed: UInt64) async throws {
    try await store.addPayload(itemID: item, vectorIndex: 0, payload: VectorPayload(floats: unitVector(seed)),
                               modelID: model, modelVersion: "1", filedAt: Fixture.now)
}

func caught<R>(_ operation: () async throws -> R) async -> (any Error)? {
    do {
        _ = try await operation()
        return nil
    } catch {
        return error
    }
}

/// A call made from inside a hook or a body: its error and the row calls it
/// sent to storage.
struct InnerCall: Sendable {
    let error: (any Error)?
    let io: Int
}

func innerCall<R>(_ tap: RowTap, _ operation: () async throws -> R) async -> InnerCall {
    let before = tap.count
    let error = await caught(operation)
    return InnerCall(error: error, io: tap.count - before)
}

func isInvalidPayload(_ error: (any Error)?) -> Bool {
    if case .invalidPayload? = error as? SynapseKitError { return true }
    return false
}

func isStoreUnavailable(_ error: (any Error)?) -> Bool {
    if case .storeUnavailable? = error as? SynapseKitError { return true }
    return false
}

func isTransactionConflict(_ error: (any Error)?) -> Bool {
    if case .transactionConflict? = error as? StorageError { return true }
    return false
}

func isTransactionEnded(_ error: (any Error)?) -> Bool {
    if case .transactionEnded? = error as? StorageError { return true }
    return false
}

/// Deadline-bounded poll: returns as soon as `condition` holds, yielding between checks.
/// Thirty seconds bounds failure within the suite's one-minute time limit.
func waitUntil(_ condition: () async -> Bool) async -> Bool {
    let clock = ContinuousClock()
    let deadline = clock.now.advanced(by: .seconds(30))
    while clock.now < deadline {
        if await condition() { return true }
        await Task.yield()
    }
    return false
}

/// True once the store holds no queued notification and no scheduled worker.
func settle(_ store: VectorStore) async -> Bool {
    await waitUntil {
        let work = await store._residentNotificationWorkForTesting()
        return work.queued == 0 && !work.scheduled
    }
}
