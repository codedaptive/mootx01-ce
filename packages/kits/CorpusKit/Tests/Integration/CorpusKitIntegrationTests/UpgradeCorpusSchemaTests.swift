import CorpusKitSchemaMigrations
import CorpusKitTestSupport
import Foundation
import PersistenceKit
import PersistenceKitSchemaMigrations
import SQLite3
import SubstrateTypes
import SynapseKit
import Testing
@testable import CorpusKit
@testable import PersistenceKitSQLite

@Suite(.serialized, .scratchDirectory)
struct UpgradeCorpusSchemaTests {
    @Test
    func corpusMigrateKeepsGenerationAndMovesTheLedgerRow() async throws {
        let (storage, dir) = try await legacySQLiteEstate()
        defer { try? FileManager.default.removeItem(at: dir) }
        #expect(try await version(storage, VectorStore.formerKitIDs[0]) == VectorStore.schemaDeclaration.version)

        try await upgrade(storage, now: testNow)
        _ = try await Corpus(storage: storage, models: [.deterministic])

        let state = try await vectorState(storage)
        #expect(state.rows == 1)
        #expect(state.generation == 3)
        #expect(try await version(storage, VectorStore.kitID) == VectorStore.schemaDeclaration.version)
        #expect(try await version(storage, VectorStore.formerKitIDs[0]) == 0)
        await storage.close()
    }

    @Test
    func corpusMigrateMovesBothLedgerRowsForTheContentEngine() async throws {
        let (storage, dir) = try await legacySQLiteEstate()
        defer { try? FileManager.default.removeItem(at: dir) }
        #expect(try await version(storage, VectorRepresentationClaims.formerKitIDs[0]) == 1)

        try await upgrade(storage, now: testNow)
        let config = try CorpusContentConfiguration(mode: .standalone, indexUnit: .wholeContent)
        _ = try await CorpusContentEngine(
            storage: storage,
            configuration: config,
            source: CorpusDocumentStore(storage: storage),
            models: [.deterministic])

        let state = try await vectorState(storage)
        #expect(state.rows == 1)
        #expect(state.generation == 3)
        #expect(try await version(storage, VectorStore.kitID) == VectorStore.schemaDeclaration.version)
        #expect(try await version(storage, VectorStore.formerKitIDs[0]) == 0)
        #expect(try await version(storage, VectorRepresentationClaims.kitID)
            == VectorRepresentationClaims.schemaDeclaration.version)
        #expect(try await version(storage, VectorRepresentationClaims.formerKitIDs[0]) == 0)
        await storage.close()
    }

    @Test
    func rowsUnderBothIdsAreLeftInPlaceByMigrate() async throws {
        let (storage, dir) = try await conflictedSQLiteEstate()
        defer { try? FileManager.default.removeItem(at: dir) }

        try await upgrade(storage, now: testNow)

        let state = try await vectorState(storage)
        #expect(state.rows == 1)
        #expect(state.generation == 3)
        #expect(try await version(storage, VectorStore.formerKitIDs[0]) == VectorStore.schemaDeclaration.version)
        #expect(try await version(storage, VectorStore.kitID) == VectorStore.schemaDeclaration.version)
        #expect(try await version(storage, VectorRepresentationClaims.formerKitIDs[0]) == 1)
        #expect(try await version(storage, VectorRepresentationClaims.kitID) == 1)
        await storage.close()
    }
    @Test(arguments: [
        (SchemaOpener.corpus, OlderLedger.basisAtVersion3),
        (.corpus, .legacyVectorRow),
        (.attachedEngine, .legacyVectorRow),
        (.standaloneEngine, .legacyVectorRow),
    ])
    func migrateBringsOlderCurrent(_ opener: SchemaOpener, _ older: OlderLedger) async throws {
        let storage = try makeScratchStorage()
        try await older.seed(storage)
        try await upgrade(storage)
        #expect(try await storage.currentSchemaVersion(for: older.upgradedKitID) == older.upgradedVersion)
        #expect(try await storage.currentSchemaVersion(for: "VectorKit") == 0)
        try await opener.open(storage)
        await storage.close()
    }

    @Test func migrateSkipsRetiredBundleRowOnAttachedStore() async throws {
        let storage = try makeScratchStorage()
        try await SchemaOpener.attachedEngine.open(storage)
        try await storage.migrate(to: SchemaDeclaration(kitID: "CorpusKit", version: 4, tables: []))
        let current = try await OpenSnapshot.snapshot(storage)
        let configuration = storage.configuration
        await storage.close()
        let lowered = try bundleSQL(storage, """
            UPDATE _storagekit_migrations SET version = version - 1
            WHERE kit_id = 'CorpusKitAttached' RETURNING kit_id
            """, flags: SQLITE_OPEN_READWRITE)
        #expect(lowered == [["CorpusKitAttached"]])
        let reopened = try SQLiteStorage(configuration: configuration)
        try await upgrade(reopened)
        #expect(try await reopened.currentSchemaVersion(for: "CorpusKit") == 4)
        #expect(try await OpenSnapshot.snapshot(reopened) == current)
        try await SchemaOpener.attachedEngine.open(reopened)
        await reopened.close()
    }

    @Test(arguments: [[SchemaOpener.corpus], [.attachedEngine], [.corpus, .attachedEngine], [.standaloneEngine]])
    func migrateOnCurrentIsNoop(_ openers: [SchemaOpener]) async throws {
        let storage = try makeScratchStorage()
        for opener in openers { try await opener.open(storage) }
        let before = try await OpenSnapshot.snapshot(storage)
        let bytes = try databaseBytes(storage)
        let probe = LedgerProbe(inner: storage)
        try await upgrade(probe)
        #expect(probe.rowCalls.withLock { $0 } == 0)
        #expect(try databaseBytes(storage) == bytes)
        #expect(try await OpenSnapshot.snapshot(storage) == before)
        await storage.close()
    }

    @Test func refusesWithoutAdmission() async throws {
        let storage = try makeScratchStorage()
        try await LegacyBundleFixture.buildLegacyV3BundleStore(storage: storage)
        let bytes = try databaseBytes(storage)
        let probe = LedgerProbe(inner: storage)
        do {
            try await upgradeCorpusSchema(
                storage: probe, admission: nil, queue: makeUpgradeQueue(),
                models: [.deterministic], now: Self.storeRowsNow)
            Issue.record("Upgrade accepted a missing admission")
        } catch let error as SchemaUpgradeNotAdmitted {
            #expect(error.description == "schema upgrade refused: not admitted by the upgrader; run mootx01 upgrade")
        }
        #expect(probe.ledgerReads.withLock { $0 } == 0)
        #expect(probe.rowCalls.withLock { $0 } == 0)
        #expect(try databaseBytes(storage) == bytes)
        #expect(try await storage.currentSchemaVersion(for: "CorpusKit") == 3)
        await storage.close()
    }
}
