// BasisChunkedPersistenceTests: upgrade tests. The suite and its traits are declared in BasisChunkedPersistenceTests.swift.

import Testing
import Foundation
import CorpusKit
import PersistenceKit
import PersistenceKitSchemaMigrations
import PersistenceKitSQLite
import CorpusKitTestSupport

extension BasisChunkedPersistenceTests {
    // MARK: - §11 Persist → close → reopen round-trip (SQLite, second connection)
    @Test("multi-part basis survives close and reopen on a second SQLite connection")
    func persistCloseReopenMultiPart() async throws {
        let url = TestScratch.directory
            .appendingPathComponent("corpuskit-chunks-reopen-\(UUID().uuidString).sqlite3")

        let basis = makeBasis(bytes: 50)

        // Write on first connection.
        do {
            let s = try SQLiteStorage(configuration: EstateConfiguration(
                estateID: UUID(),
                backend: .sqlite(url: url, busyTimeout: 5.0)))
            let basisStore = try await migrateAndStore(s)
            try await basisStore.upsert(PersistedBasis(
                modelID: modelID, modelVersion: modelVersion,
                basis: basis, trainedAt: now, trainedChunkCount: 9
            ))
            await s.close()
        }

        // Read on a SECOND connection. A declaration lives on the instance that
        // registered it, so the reopened instance registers BasisStore's
        // declaration through `openExisting` before reading (S-205): no DDL, and
        // reads decode by the declared column types. The schema itself was
        // migrated on the first connection.
        let s2 = try SQLiteStorage(configuration: EstateConfiguration(
            estateID: UUID(),
            backend: .sqlite(url: url, busyTimeout: 5.0)))
        try await s2.openExisting(schema: BasisStore.schemaDeclaration)
        let basisStore2 = BasisStore(storage: s2, chunkByteLimit: testChunkLimit)
        let loaded = try await basisStore2.load(modelID: modelID, modelVersion: modelVersion)

        #expect(loaded?.basis == basis,
                "multi-part basis must survive close+reopen on a second, declared SQLite connection")
        #expect(loaded?.trainedChunkCount == 9)
        await s2.close()
    }

    // MARK: - §10 Upgraded estate
    /// A basis table that already exists at v2 must end up with a REAL
    /// 3-column primary key after migration, so multi-part writes work.
    ///
    /// Every other test in this suite migrates a FRESH database, where the table is
    /// created directly at the current version and the PK is correct by
    /// construction. No test covered the upgrade path, where the v2→v3
    /// `ALTER TABLE ADD COLUMN` left the 2-column PK in place
    /// (SQLite cannot alter a primary key), so the first multi-part write on
    /// every real estate died with a unique-constraint violation.
    @Test("upgraded estate: v2 table gains a real 3-column PK and accepts multi-part writes")
    func upgradedEstateAcceptsMultiPartWrites() async throws {
        let storage = try scratch()

        // Start life as a pre-chunking estate.
        try await storage.migrate(to: legacySchemaV2)

        // A legacy single-blob basis already on disk, as a real estate has.
        let legacyStore = store(storage)
        try await migrateSchema(of: storage, to: BasisStore.schemaDeclaration, admission: mintSchemaUpgradeAdmission())

        // Now the estate is upgraded. A multi-part basis MUST persist: 40 bytes
        // at a 16-byte chunk limit is 3 parts, which collides immediately on a
        // 2-column PK.
        let basis = makeBasis(bytes: 40)
        let row = PersistedBasis(
            modelID: modelID,
            modelVersion: modelVersion,
            basis: basis,
            trainedAt: now,
            trainedChunkCount: 3)
        try await legacyStore.upsert(row)

        let loaded = try await legacyStore.load(modelID: modelID, modelVersion: modelVersion)
        #expect(loaded?.basis == basis,
                "a multi-part basis must round-trip byte-for-byte on an UPGRADED estate, not just a fresh one")
        #expect(loaded?.trainedChunkCount == 3)
        await storage.close()
    }

    /// A fielded estate whose ledger reads v3 already holds MULTI-PART bases
    /// under the 3-column key (the v2 → v3 step added the column; a 256 MB
    /// chunked random-indexing basis is five rows on a 24k-chunk estate). The
    /// v3 → v4 rebuild must carry every row's own part_index: copying them all
    /// as part 0 collided on the new key and failed `mootx01 upgrade` on the
    /// lme-s-wings and convomem benchmark estates.
    @Test("upgraded estate: a multi-part basis stored at v3 survives the v3 → v4 rebuild part for part")
    func upgradedEstateKeepsMultiPartBasisAcrossV4Rebuild() async throws {
        let storage = try scratch()
        let current = BasisStore.schemaDeclaration
        // The v3 shape as the fielded estates carry it: the current table (the
        // 3-column key, part_index present), the ledger at 3, no migrations.
        let ledgerV3 = SchemaDeclaration(kitID: current.kitID, version: 3, tables: current.tables)
        try await storage.migrate(to: ledgerV3)
        let basis = makeBasis(bytes: 50)   // 4 parts at the 16-byte limit
        try await store(storage).upsert(PersistedBasis(
            modelID: modelID, modelVersion: modelVersion, basis: basis, trainedAt: now, trainedChunkCount: 5))
        #expect(try await storage.rowStore.count(table: "corpus_provider_basis", where: nil) == 4)

        try await migrateSchema(of: storage, to: current, admission: mintSchemaUpgradeAdmission())

        #expect(try await storage.rowStore.count(table: "corpus_provider_basis", where: nil) == 4,
                "every part row survives the rebuild")
        let loaded = try await store(storage).load(modelID: modelID, modelVersion: modelVersion)
        #expect(loaded?.basis == basis, "the multi-part basis reassembles byte for byte after the rebuild")
        #expect(loaded?.trainedChunkCount == 5)
        await storage.close()
    }
}
