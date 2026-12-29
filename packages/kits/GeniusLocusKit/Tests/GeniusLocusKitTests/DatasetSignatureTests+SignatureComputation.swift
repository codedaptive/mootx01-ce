// DatasetSignatureTests+SignatureComputation.swift
// DatasetSignatureTests: determinism, empty dataset, schema sensitivity, isolation, drawer signatures (suite declared in DatasetSignatureTests.swift).

import Testing
import Foundation
import SubstrateKernel
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
@testable import GeniusLocusKit

extension DatasetSignatureTests {
    // MARK: - Determinism: same input → same bytes

    @Test("computeDatasetSignatures is deterministic: same input twice → identical hex")
    func computeSignaturesDeterminism() async throws {
        let datasetId = UUID()
        let schema = DatasetSchema(
            columns: [
                ColumnDeclaration(name: "id",   type: .int),
                ColumnDeclaration(name: "name", type: .text),
            ],
            primaryKeyColumn: nil
        )
        let columns: [DatasetColumnSummary] = [
            DatasetColumnSummary(name: "id",   dataType: "INTEGER"),
            DatasetColumnSummary(name: "name", dataType: "TEXT"),
        ]
        let (kit, handle, drawer, datasetStore) = try await openEstateWithDataset(
            datasetId: datasetId, schema: schema, columns: columns
        )
        try await datasetStore.appendRows(id: datasetId, rows: [
            ["id": .int(1), "name": .text("alice")],
            ["id": .int(2), "name": .text("bob")],
        ])
        let now = Date()
        let sampledRows = try await datasetStore.queryRows(
            id: datasetId, predicate: nil, orderBy: [],
            limit: datasetSignatureSampleSize, offset: nil, columns: nil
        )
        // Dictionary(uniqueKeysWithValues:) does not accept async closures in Swift 6.
        // Collect stats sequentially via an explicit loop.
        var statsByCol: [String: ColumnStats] = [:]
        for col in columns {
            statsByCol[col.name] = try await datasetStore.columnStats(id: datasetId, column: col.name)
        }

        // First call.
        let updated1 = try await kit.computeDatasetSignatures(
            handle: handle, drawerId: drawer.id,
            columns: columns, columnStats: statsByCol,
            sampledRows: sampledRows, now: now
        )
        let content1 = try DatasetHandleContent.decode(from: updated1.content)

        // Second call (idempotent — same drawer, same inputs).
        let updated2 = try await kit.computeDatasetSignatures(
            handle: handle, drawerId: drawer.id,
            columns: columns, columnStats: statsByCol,
            sampledRows: sampledRows, now: now
        )
        let content2 = try DatasetHandleContent.decode(from: updated2.content)

        #expect(
            content1.tableSignature == content2.tableSignature,
            "tableSignature must be identical across two calls with the same input"
        )
        #expect(
            content1.columnSignatures == content2.columnSignatures,
            "columnSignatures must be identical across two calls with the same input"
        )
        // Both signature strings must be 64-character lowercase hex (SHA-256 digest).
        #expect(content1.tableSignature?.count == 64,
                "tableSignature must be a 64-char hex string")
        for (_, sig) in content1.columnSignatures ?? [:] {
            #expect(sig.count == 64, "each column signature must be a 64-char hex string")
        }
    }

    // MARK: - Empty dataset

    @Test("empty dataset (no rows, no columns) produces valid signatures")
    func emptyDataset() async throws {
        let datasetId = UUID()
        let schema = DatasetSchema(columns: [], primaryKeyColumn: nil)
        let (kit, handle, drawer, _) = try await openEstateWithDataset(
            datasetId: datasetId, schema: schema, columns: []
        )
        let updated = try await kit.computeDatasetSignatures(
            handle: handle, drawerId: drawer.id,
            columns: [], columnStats: [:], sampledRows: [], now: Date()
        )
        let content = try DatasetHandleContent.decode(from: updated.content)
        #expect(content.tableSignature != nil,
                "tableSignature must be set even for an empty dataset")
        #expect(content.tableSignature?.count == 64,
                "tableSignature must be a 64-char SHA-256 hex string")
        #expect(content.columnSignatures?.isEmpty == true,
                "columnSignatures must be an empty map for a schema with no columns")
    }

    // MARK: - Schema content affects the signature

    @Test("different column names produce different table signatures")
    func differentColumnNamesProduceDifferentSignatures() {
        let p1 = DatasetSignatureComputer.tableSignaturePreimage(
            columns: [DatasetColumnSummary(name: "a", dataType: "INTEGER")],
            sampledRows: []
        )
        let p2 = DatasetSignatureComputer.tableSignaturePreimage(
            columns: [DatasetColumnSummary(name: "b", dataType: "INTEGER")],
            sampledRows: []
        )
        #expect(p1 != p2, "different column names must produce different preimages")
    }

    @Test("different declared types produce different column signatures")
    func differentDeclaredTypesProduceDifferentColumnSignatures() {
        let stats = ColumnStats(count: 0, distinctCount: 0, nullCount: 0,
                                min: .null, max: .null)
        let p1 = DatasetSignatureComputer.columnSignaturePreimage(
            name: "x", dataType: "INTEGER", stats: stats, topKValues: []
        )
        let p2 = DatasetSignatureComputer.columnSignaturePreimage(
            name: "x", dataType: "TEXT", stats: stats, topKValues: []
        )
        #expect(p1 != p2, "different declared types must produce different preimages")
    }

    // MARK: - Column signature isolation

    @Test("same column input always produces the same preimage bytes")
    func columnSignatureIsolation() {
        let stats = ColumnStats(count: 5, distinctCount: 3, nullCount: 2,
                                min: .int(1), max: .int(10))
        let topK: [(value: TypedValue, count: UInt64)] = [(.int(1), 3), (.int(2), 2)]
        let p1 = DatasetSignatureComputer.columnSignaturePreimage(
            name: "score", dataType: "INTEGER", stats: stats, topKValues: topK
        )
        let p2 = DatasetSignatureComputer.columnSignaturePreimage(
            name: "score", dataType: "INTEGER", stats: stats, topKValues: topK
        )
        #expect(p1 == p2, "identical inputs must produce identical column preimage bytes")
    }

    // MARK: - Dreaming / matrix safety

    @Test("computeDatasetSignatures: returned drawer has tableSignature set (not nil)")
    func dramerSignaturesNotNil() async throws {
        let datasetId = UUID()
        let schema = DatasetSchema(
            columns: [ColumnDeclaration(name: "v", type: .int)],
            primaryKeyColumn: nil
        )
        let columns = [DatasetColumnSummary(name: "v", dataType: "INTEGER")]
        let (kit, handle, drawer, datasetStore) = try await openEstateWithDataset(
            datasetId: datasetId, schema: schema, columns: columns
        )
        try await datasetStore.appendRows(id: datasetId, rows: [["v": .int(42)]])
        let sampledRows = try await datasetStore.queryRows(
            id: datasetId, predicate: nil, orderBy: [],
            limit: datasetSignatureSampleSize, offset: nil, columns: nil
        )
        // Dictionary(uniqueKeysWithValues:) does not accept async closures in Swift 6.
        var statsMap: [String: ColumnStats] = [:]
        for col in columns {
            statsMap[col.name] = try await datasetStore.columnStats(id: datasetId, column: col.name)
        }
        let updated = try await kit.computeDatasetSignatures(
            handle: handle, drawerId: drawer.id,
            columns: columns, columnStats: statsMap,
            sampledRows: sampledRows, now: Date()
        )
        let content = try DatasetHandleContent.decode(from: updated.content)
        #expect(content.tableSignature != nil,
                "tableSignature must be non-nil after computeDatasetSignatures")
        #expect(content.columnSignatures?["v"] != nil,
                "columnSignatures[\"v\"] must be non-nil after computeDatasetSignatures")
    }
}
