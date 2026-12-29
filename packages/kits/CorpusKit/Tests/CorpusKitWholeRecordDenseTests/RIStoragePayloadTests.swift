// RIStoragePayloadTests.swift
//
// Whole-record float rows are stored through `RIRepresentation.storagePayload`
// on every CorpusContentEngine write path, so both ports persist the same bytes
// for each RI identity. Expected bytes come from the shared representation fixture.
// The recompose path also files its row at the record's capture date (S-202).

import CorpusKitTestSupport
import Testing
import Foundation
import EngramLib
import PersistenceKit
@testable import PersistenceKitSQLite
import SynapseKit

@testable import CorpusKit
@testable import CorpusKitWholeRecordDense

private struct StoragePayloadFixture: Decodable {
    struct Known: Decodable { let prefix: [Float] }
    struct Case: Decodable {
        let modelId: String; let dimensions: Int; let kind: String
        let prefixHex: String; let byteCount: Int; let scaleBits: UInt32?
    }
    let knownQuantization: Known
    let storagePayload: [Case]

    static func load() throws -> Self {
        let kits = URL(fileURLWithPath: #filePath).deletingLastPathComponent().deletingLastPathComponent()
            .deletingLastPathComponent().deletingLastPathComponent()
        return try JSONDecoder().decode(Self.self, from: Data(contentsOf:
            kits.appendingPathComponent("GeniusLocusKit/Tests/Fixtures/adr032033/P02-representations.json")))
    }
}

/// Returns the fixture prefix zero-extended to the case's dimensions for every
/// text, so the stored payload is fully determined by the fixture.
private struct FixtureVectorProvider: EmbeddingProvider, @unchecked Sendable {
    let modelID: String
    let modelVersion: String = "1.1.0"
    let vector: [Float]
    func embed(_ text: String) async throws -> Engram { Engram.zero }
    func embedFloat(_ text: String) async throws -> [Float] { vector }
}

@Suite("RI storage payload parity", .serialized, .scratchDirectory)
struct RIStoragePayloadTests {
    private let now = Date(timeIntervalSince1970: 1_700_000_000)
    private let id: CorpusContentID = "ri-record"

    private func makeEngine(_ expected: StoragePayloadFixture.Case, prefix: [Float]) async throws
        -> CorpusContentEngine
    {
        try await makeEngine(expected, prefix: prefix, on: try makeScratchStorage(), capturedAt: now)
    }

    /// An engine over `storage` whose one document was captured at `capturedAt`.
    private func makeEngine(
        _ expected: StoragePayloadFixture.Case, prefix: [Float], on storage: any Storage, capturedAt: Date
    ) async throws -> CorpusContentEngine {
        let config = try CorpusContentConfiguration(mode: .standalone, indexUnit: .wholeContent)
        try await migrateStandaloneProfile(storage)
        let store = CorpusDocumentStore(storage: storage)
        _ = try await store.put("random indexing storage payload parity", id: id, now: capturedAt)
        let vector = prefix + Array(repeating: 0, count: expected.dimensions - prefix.count)
        return try await CorpusContentEngine(
            storage: storage, configuration: config, source: store,
            models: [.randomIndexing(provider: FixtureVectorProvider(modelID: expected.modelId, vector: vector))])
    }

    private func stored(_ engine: CorpusContentEngine, _ modelID: String) async throws -> VectorPayload {
        let vectors = await engine.scopedLSAResources().vectorStore
        return try #require(try await vectors.getPayload(itemID: id, vectorIndex: 1, modelID: modelID))
    }

    private func expectFixtureBytes(_ payload: VectorPayload, _ expected: StoragePayloadFixture.Case, _ path: String) {
        let digits = Array(expected.prefixHex.utf8)
        let prefix = stride(from: 0, to: digits.count, by: 2).map {
            UInt8(String(decoding: digits[$0..<$0 + 2], as: UTF8.self), radix: 16)!
        }
        #expect(payload.kind == (expected.kind == "int8" ? .int8 : .float32), "\(path) \(expected.modelId)")
        #expect(payload.dim == UInt32(expected.dimensions), "\(path) \(expected.modelId)")
        #expect(payload.scale?.bitPattern == expected.scaleBits, "\(path) \(expected.modelId)")
        #expect(payload.bytes.count == expected.byteCount, "\(path) \(expected.modelId)")
        #expect(Array(payload.bytes.prefix(prefix.count)) == prefix, "\(path) \(expected.modelId)")
        #expect(payload.bytes.dropFirst(prefix.count).allSatisfy { $0 == 0 }, "\(path) \(expected.modelId)")
    }

    @Test("the index path stores the shared fixture bytes for every model")
    func indexPathStoresFixtureBytes() async throws {
        try await GlobalTestLock.shared.withSharedLock {
            let f = try StoragePayloadFixture.load()
            for expected in f.storagePayload {
                let engine = try await makeEngine(expected, prefix: f.knownQuantization.prefix)
                try await engine.reindex(now: now)
                expectFixtureBytes(try await stored(engine, expected.modelId), expected, "index")
            }
        }
    }

    @Test("the recompose path stores the shared fixture bytes for every model")
    func recomposePathStoresFixtureBytes() async throws {
        try await GlobalTestLock.shared.withSharedLock {
            let f = try StoragePayloadFixture.load()
            for expected in f.storagePayload {
                let engine = try await makeEngine(expected, prefix: f.knownQuantization.prefix)
                #expect(try await engine.recomposeDenseVector(id: id))
                expectFixtureBytes(try await stored(engine, expected.modelId), expected, "recompose")
            }
        }
    }

    /// S-202: the public recompose verb files the float row it rewrites at the
    /// record's capture date. The document is captured long before the recompose
    /// runs, so a row filed when the recompose runs fails. The float row must
    /// exist for every model: a provider that wrote no row cannot pass.
    @Test("the recompose path files the float row at the record's capture date")
    func recomposePathFilesAtRecordCaptureDate() async throws {
        try await GlobalTestLock.shared.withSharedLock {
            let capturedMillis: Int64 = 1_000_000
            let captured = Date(timeIntervalSince1970: Double(capturedMillis) / 1000)
            let f = try StoragePayloadFixture.load()
            for expected in f.storagePayload {
                let storage = try makeScratchStorage()
                let engine = try await makeEngine(
                    expected, prefix: f.knownQuantization.prefix, on: storage, capturedAt: captured)
                #expect(try await engine.recomposeDenseVector(id: id))
                // The float row exists for this model.
                _ = try await stored(engine, expected.modelId)
                let rows = try await storage.rowStore.query(
                    table: "vectors",
                    where: .eq(Column(table: "vectors", name: "item_id"), .text(id)),
                    orderBy: [], limit: nil, offset: nil)
                try #require(!rows.isEmpty, "recompose wrote no vector row for \(expected.modelId)")
                for row in rows {
                    guard case let .timestamp(filed)? = row["filed_at"] else {
                        Issue.record("\(expected.modelId): filed_at does not decode as a timestamp")
                        continue
                    }
                    let filedMillis = Int64((filed.timeIntervalSince1970 * 1000).rounded())
                    #expect(filedMillis == capturedMillis,
                            "\(expected.modelId): the recomposed row is filed at \(filedMillis), not the capture date \(capturedMillis)")
                }
            }
        }
    }
}
