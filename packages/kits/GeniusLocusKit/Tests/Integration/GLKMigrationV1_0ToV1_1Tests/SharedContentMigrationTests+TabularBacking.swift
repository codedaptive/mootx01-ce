#if GLK_MIGRATION_V1_0_TO_V1_1

import Testing
import Foundation
import PersistenceKitSchemaMigrations
import CorpusKit
import CorpusKitProviders
import LocusKit
import PersistenceKit
import PersistenceKitSQLite
import SynapseKit
import EngramLib
import SubstrateTypes
@testable import GeniusLocusKitSchemaMigrations
import SQLCipher
@testable import GeniusLocusKit

// SharedContentMigrationTests: an MX tabular backing table and its handle survive migration,
// reclaim and reopen.

extension SharedContentMigrationTests {
    @Test func mxTabularBackingTableAndHandleSurviveMigrationReclaimAndReopen() async throws {
        let (kit, handle, storage, _, url) = try await makeLegacyEstate(
            drawerContents: ["ordinary drawer beside a protected dataset"])
        defer { try? FileManager.default.removeItem(at: url) }

        let datasetID = UUID()
        let tableName = datasetTableName(datasetID)
        let datasetStore = try storage.datasetStore
        let columns = [
            ColumnDeclaration(name: "id", type: .int, nullable: false),
            ColumnDeclaration(name: "label", type: .text, nullable: false),
            ColumnDeclaration(name: "score", type: .float, nullable: true),
            ColumnDeclaration(name: "note", type: .text, nullable: true),
        ]
        try await datasetStore.createDataset(
            id: datasetID,
            schema: DatasetSchema(columns: columns, primaryKeyColumn: "id"),
            indexes: [DatasetIndexDeclaration(column: "label")])
        try await datasetStore.appendRows(id: datasetID, rows: [
            ["id": .int(2), "label": .text("beta"), "score": .float(2.5), "note": .null],
            ["id": .int(1), "label": .text("alpha"), "score": .float(1.25), "note": .text("kept")],
        ])
        let estate = try await kit.estate(for: handle)
        let summaries = [
            DatasetColumnSummary(name: "id", dataType: "INTEGER"),
            DatasetColumnSummary(name: "label", dataType: "TEXT"),
            DatasetColumnSummary(name: "score", dataType: "REAL"),
            DatasetColumnSummary(name: "note", dataType: "TEXT"),
        ]
        let datasetDrawer = try await estate.captureDatasetHandle(
            datasetId: datasetID, columns: summaries, rowCount: 2,
            sourceDescription: "migration preservation fixture", room: "datasets",
            addedBy: "SharedContentMigrationTests",
            latticeAnchor: LatticeAnchor(udcCode: "004"), now: now)
        let order = [OrderClause(
            column: Column(table: "", name: "id"), direction: .ascending)]
        let rowsBefore = try await datasetStore.queryRows(
            id: datasetID, predicate: nil, orderBy: order,
            limit: nil, offset: nil, columns: nil)
        func rowSnapshot(_ rows: [StorageRow]) -> [String] {
            rows.map { DatabaseInventory.canonicalRowEncoding($0) }
        }
        var statsBefore: [String: ColumnStats] = [:]
        for column in summaries {
            statsBefore[column.name] = try await datasetStore.columnStats(
                id: datasetID, column: column.name)
        }
        let signedDrawer = try await kit.computeDatasetSignatures(
            handle: handle, drawerId: datasetDrawer.id,
            columns: summaries, columnStats: statsBefore,
            sampledRows: rowsBefore, now: now)
        let handleJSONBefore = signedDrawer.content

        func schemaRows(_ target: any Storage) async throws -> [StorageRow] {
            try await target.rowStore.query(
                table: "sqlite_master",
                where: .and([
                    .in(Column(table: "sqlite_master", name: "type"), [.text("table"), .text("index")]),
                    .or([
                        .eq(Column(table: "sqlite_master", name: "name"), .text(tableName)),
                        .eq(
                            Column(table: "sqlite_master", name: "name"),
                            .text(datasetIndexName(datasetID, column: "label")))
                    ])
                ]),
                orderBy: [OrderClause(
                    column: Column(table: "sqlite_master", name: "name"),
                    direction: .ascending)],
                limit: nil, offset: nil, columns: ["type", "name", "sql"])
        }
        let ddlBefore = try await schemaRows(storage)
        #expect(ddlBefore.count == 2)

        _ = try await kit.runSharedContentMigration(handle: handle, admission: mintSchemaUpgradeAdmission(), now: now)
        _ = try await kit.completeSharedContentReclaim(handle: handle, admission: mintSchemaUpgradeAdmission(), now: now)

        // Dataset handles are explicitly excluded from CorpusKit: their JSON
        // is compact schema/provenance metadata, not agentic text to vectorize.
        let datasetVectors = try await storage.rowStore.query(
            table: "vectors",
            where: .eq(
                Column(table: "vectors", name: "item_id"), .text(datasetDrawer.id)),
            orderBy: [], limit: nil, offset: nil)
        #expect(datasetVectors.isEmpty)

        let configuration = storage.configuration
        try await kit.close(handle)
        await storage.close()
        let reopened = try SQLiteStorage(configuration: configuration)
        let reopenedDataset = reopened.datasetStore
        let rowsAfter = try await reopenedDataset.queryRows(
            id: datasetID, predicate: nil, orderBy: order,
            limit: nil, offset: nil, columns: nil)
        #expect(rowSnapshot(rowsAfter) == rowSnapshot(rowsBefore))
        for column in summaries {
            #expect(try await reopenedDataset.columnStats(
                id: datasetID, column: column.name) == statsBefore[column.name])
        }
        #expect(rowSnapshot(try await schemaRows(reopened)) == rowSnapshot(ddlBefore))
        let handleRows = try await reopened.rowStore.query(
            table: "drawers",
            where: .eq(
                Column(table: "drawers", name: "id"), .text(datasetDrawer.id)),
            orderBy: [], limit: 1, offset: nil)
        #expect(handleRows.count == 1)
        #expect(handleRows.first?["content"] == .text(handleJSONBefore))
        let decoded = try DatasetHandleContent.decode(from: handleJSONBefore)
        #expect(decoded.tableSignature != nil)
        #expect(decoded.columnSignatures?.count == summaries.count)
        await reopened.close()
    }
}

#endif
