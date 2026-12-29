// CheckpointProbeTests.swift
//
// QUEUEKIT_SPEC "Retained operational checkpoints": `hasCheckpoint` is one
// `limit 1` probe that reads no payload, for the stream-qualified key and the
// legacy bare id alike. A recording row store sits between the checkpoint
// store and InMemory storage and captures what each query asked for and what
// it returned.

import Testing
import Foundation
import SubstrateTypes
import PersistenceKit
import PersistenceKitInMemory
@testable import QueueKit

@Suite("QueueCheckpointStore.hasCheckpoint probe shape (QUEUEKIT_SPEC retained checkpoints)")
struct CheckpointProbeTests {

    /// Many bare-id checkpoint rows with large payloads under one prefix, and
    /// no stream-qualified row: the call falls through to the bare-id probe.
    /// Every query it issues asks for at most one row and leaves `payload` out
    /// of its projection, and no payload comes back. The other-stream row and
    /// the non-checkpoint row sort ahead of the real checkpoints, so a probe
    /// that limited first and fenced afterwards would answer false.
    @Test func bareIDFallbackIsOneRowWithoutPayload() async throws {
        let inner = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        let recorder = QueryRecorder()
        let storage = RecordingStorage(inner: inner, recorder: recorder)
        try await PersistenceKitBackend.openSchema(on: storage)
        let store = try QueueCheckpointStore(queue: QueueKit(backend: PersistenceKitBackend(storage: storage)))
        let stream = StreamID(rawValue: "probe")
        func insertBare(_ id: String, stream: String, status: String) async throws {
            try await insertRow(into: inner, id: id, stream: stream, status: status)
        }
        try await insertBare("bar-a", stream: "other", status: "checkpoint")
        try await insertBare("bar-b", stream: stream.rawValue, status: "new")
        for i in 0..<64 { try await insertBare("bar-c\(i)", stream: stream.rawValue, status: "checkpoint") }

        await recorder.reset()
        #expect(try await store.hasCheckpoint(stream: stream, idPrefix: "bar"))
        let probes = await recorder.queries
        #expect(!probes.isEmpty)
        for probe in probes {
            #expect(probe.limit == 1, "probe asked for \(String(describing: probe.limit)) rows")
            #expect(probe.columns != nil && !(probe.columns ?? []).contains("payload"),
                "probe projection \(String(describing: probe.columns)) reads the payload")
            #expect(probe.rowsReturned <= 1)
            #expect(!probe.payloadReturned)
        }

        // The fence is part of the probe: another stream's bare row and a
        // non-checkpoint row of this stream are not checkpoints of `stream`.
        #expect(!(try await store.hasCheckpoint(stream: stream, idPrefix: "bar-a")))
        #expect(!(try await store.hasCheckpoint(stream: stream, idPrefix: "bar-b")))
        #expect(try await store.hasCheckpoint(stream: StreamID(rawValue: "other"), idPrefix: "bar-a"))
    }

    /// Nothing reserves the `checkpoint:` id namespace on enqueue, so another
    /// stream's row and an ordinary job of this stream can carry raw ids inside
    /// the stream-qualified key range. Both sort ahead of the real qualified
    /// checkpoint, so a qualified probe that limited first and fenced
    /// afterwards would get one of them back and answer false.
    @Test func qualifiedProbeFencesInTheWhere() async throws {
        let inner = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        let recorder = QueryRecorder()
        let storage = RecordingStorage(inner: inner, recorder: recorder)
        try await PersistenceKitBackend.openSchema(on: storage)
        let store = try QueueCheckpointStore(queue: QueueKit(backend: PersistenceKitBackend(storage: storage)))
        let stream = StreamID(rawValue: "probe")
        let qualified = QueueCheckpointStore.checkpointKey(JobID(rawValue: "bar"), stream)

        try await insertRow(into: inner, id: qualified + "-a", stream: "other", status: "checkpoint")
        try await insertRow(into: inner, id: qualified + "-b", stream: stream.rawValue, status: "new")
        try await insertRow(into: inner, id: qualified + "-c", stream: stream.rawValue, status: "checkpoint")

        await recorder.reset()
        #expect(try await store.hasCheckpoint(stream: stream, idPrefix: "bar"))
        let probes = await recorder.queries
        #expect(probes.count == 1, "the qualified probe alone should answer, got \(probes.count) queries")
        for probe in probes {
            #expect(probe.limit == 1, "probe asked for \(String(describing: probe.limit)) rows")
            #expect(probe.columns != nil && !(probe.columns ?? []).contains("payload"),
                "probe projection \(String(describing: probe.columns)) reads the payload")
            #expect(probe.rowsReturned <= 1)
            #expect(!probe.payloadReturned)
        }

        // The look-alike rows alone are not checkpoints of `stream`.
        #expect(!(try await store.hasCheckpoint(stream: stream, idPrefix: "bar-a")))
        #expect(!(try await store.hasCheckpoint(stream: stream, idPrefix: "bar-b")))
    }
}

/// Inserts one queue row straight into the inner storage, bypassing enqueue,
/// with a large payload so a probe that read it would show.
private func insertRow(into storage: InMemoryStorage, id: String, stream: String, status: String) async throws {
    _ = try await storage.rowStore.insert(table: queueKitTableName, values: [
        "id": .text(id), "stream_id": .text(stream), "physical_time": .int(1), "logical_count": .int(0),
        "node_id": .int(1), "priority": .int(50), "status": .text(status),
        "payload": .blob(Data(repeating: 0xAB, count: 16_384)), "extensions": .text("{}"),
    ])
}

/// One recorded row-store query: what it asked for and what it returned.
struct RecordedQuery: Sendable {
    let limit: Int?
    let columns: [String]?
    let rowsReturned: Int
    let payloadReturned: Bool
}

/// Collects the queries the recording row store forwards.
actor QueryRecorder {
    private(set) var queries: [RecordedQuery] = []
    func reset() { queries = [] }
    func record(limit: Int?, columns: [String]?, rows: [StorageRow]) {
        queries.append(RecordedQuery(limit: limit, columns: columns, rowsReturned: rows.count,
            payloadReturned: rows.contains { $0["payload"] != nil }))
    }
}

/// Forwarding row store that records every read.
struct RecordingRowStore: RowStore {
    let inner: any RowStore
    let recorder: QueryRecorder

    func insert(table: String, values: [String: TypedValue]) async throws -> RowHandle {
        try await inner.insert(table: table, values: values)
    }
    func upsert(table: String, values: [String: TypedValue], conflictColumns: [String]) async throws -> RowHandle {
        try await inner.upsert(table: table, values: values, conflictColumns: conflictColumns)
    }
    func update(table: String, values: [String: TypedValue], where predicate: StoragePredicate) async throws -> Int {
        try await inner.update(table: table, values: values, where: predicate)
    }
    func delete(table: String, where predicate: StoragePredicate) async throws -> Int {
        try await inner.delete(table: table, where: predicate)
    }
    func query(
        table: String, where predicate: StoragePredicate?, orderBy: [OrderClause],
        limit: Int?, offset: Int?
    ) async throws -> [StorageRow] {
        let rows = try await inner.query(table: table, where: predicate, orderBy: orderBy, limit: limit, offset: offset)
        await recorder.record(limit: limit, columns: nil, rows: rows)
        return rows
    }
    func query(
        table: String, where predicate: StoragePredicate?, orderBy: [OrderClause],
        limit: Int?, offset: Int?, columns: [String]?
    ) async throws -> [StorageRow] {
        let rows = try await inner.query(table: table, where: predicate, orderBy: orderBy,
            limit: limit, offset: offset, columns: columns)
        await recorder.record(limit: limit, columns: columns, rows: rows)
        return rows
    }
    func count(table: String, where predicate: StoragePredicate?) async throws -> Int {
        try await inner.count(table: table, where: predicate)
    }
}

/// Forwarding storage whose row store records reads.
struct RecordingStorage: Storage {
    let inner: InMemoryStorage
    let recorder: QueryRecorder

    var configuration: EstateConfiguration { inner.configuration }
    var rowStore: any RowStore { RecordingRowStore(inner: inner.rowStore, recorder: recorder) }
    var blobStore: any BlobStore { inner.blobStore }
    var auditLog: any AuditLog { inner.auditLog }
    var observer: any StorageObserver { inner.observer }

    func open(schema: SchemaDeclaration) async throws { try await inner.open(schema: schema) }
    func close() async { await inner.close() }
    func currentSchemaVersion() async throws -> Int { try await inner.currentSchemaVersion() }
    func currentSchemaVersion(for kitID: String) async throws -> Int {
        try await inner.currentSchemaVersion(for: kitID)
    }
    func renameSchemaKit(from oldKitID: String, to newKitID: String) async throws -> SchemaKitRenameOutcome {
        try await inner.renameSchemaKit(from: oldKitID, to: newKitID)
    }
    func migrate(to schema: SchemaDeclaration) async throws { try await inner.migrate(to: schema) }
    func transaction<T: Sendable>(
        isolation: IsolationLevel,
        _ block: @Sendable (any StorageTransaction) async throws -> T
    ) async throws -> T {
        try await inner.transaction(isolation: isolation, block)
    }
}
