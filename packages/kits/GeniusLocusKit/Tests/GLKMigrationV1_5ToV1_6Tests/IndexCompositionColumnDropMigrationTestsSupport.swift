#if GLK_MIGRATION_V1_5_TO_V1_6

import CorpusKit
import Foundation
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitSQLite
import Testing
@testable import GeniusLocusKitSchemaMigrations

@testable import GeniusLocusKit

// Shared setup for the IndexCompositionColumnDropMigrationTests suite: the owner, instant and checkpoint
// kit id, the v3 checkpoint layout and row, the estate maker and the row reader.

let testOwner = OwnerCredentials(ownerIdentifier: "test-owner-mig16")
let testNow = Date(timeIntervalSince1970: 1_756_000_000)
let checkpointKitID = CorpusIndexStateStore.schemaDeclaration.kitID

/// The v3 checkpoint layout: the current declaration's tables plus the
/// retired column, recorded under `kitID` at version 3 with no migrations,
/// exactly what a populated estate carries before the capsule runs.
func legacyCheckpointDeclaration(kitID: String) -> SchemaDeclaration {
    let current = CorpusIndexStateStore.schemaDeclaration
    let tables = current.tables.map { table -> TableDeclaration in
        guard table.name == "corpus_index_state" else { return table }
        return TableDeclaration(
            name: table.name,
            columns: table.columns + [
                ColumnDeclaration(
                    name: "composition_policy", type: .text, nullable: false,
                    defaultValue: .text(""))
            ],
            primaryKey: table.primaryKey)
    }
    return SchemaDeclaration(kitID: kitID, version: 3, tables: tables, indices: current.indices)
}

/// One checkpoint row carrying a policy id in the retired column.
func insertLegacyCheckpoint(_ storage: any Storage) async throws {
    _ = try await storage.rowStore.insert(table: "corpus_index_state", values: [
        "content_id": .text("content-1"),
        "revision": .int(2),
        "digest": .text("digest-1"),
        "index_version": .int(7),
        "applied_cursor": .null,
        "updated_at": .timestamp(testNow),
        // Bit 0 (removed) stays clear: the row is live, so the chain's
        // 1.17 -> 1.18 tombstone hop leaves it as written.
        "operational_bitmap": .bitmap(2),
        "composition_policy": .text("lex=original;dense=original"),
    ])
}

/// An estate on `storage` stamped at `stamp` (or unstamped when nil), whose
/// corpus_index_state table carries the retired column and one row. The
/// checkpoint ledger is recorded under CorpusKitIndexState at v3 when
/// `withLedgerRow`, or under a composite-style id otherwise (no
/// CorpusKitIndexState row, the shape a provisioned estate has).
func makeEstate(
    storage: any Storage,
    stampedAt stamp: EstateFormatVersion?,
    withLedgerRow: Bool = true
) async throws -> (kit: GeniusLocusKit, handle: EstateHandle) {
    _ = try await LocusKit.Estate.create(storage: storage, owner: testOwner, now: testNow)
    let legacy = legacyCheckpointDeclaration(
        kitID: withLedgerRow ? checkpointKitID : "CompositeFixture")
    try await storage.migrate(to: legacy)
    try await insertLegacyCheckpoint(storage)
    if let stamp {
        try await EstateFormatStore(storage: storage).stamp(stamp, now: testNow)
    }
    let kit = GeniusLocusKit()
    let handle = try await kit.open(
        storage: storage,
        owner: testOwner,
        identityKeyStore: InMemoryEstateIdentityKeyStore(), now: testNow
    )
    return (kit, handle)
}

func inMemory() -> InMemoryStorage {
    InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
}

/// The one checkpoint row, as the row store reads it back.
func checkpointRow(_ storage: any Storage) async throws -> StorageRow {
    let rows = try await storage.rowStore.query(table: "corpus_index_state")
    #expect(rows.count == 1)
    return rows.first ?? StorageRow(values: [:])
}

#endif // GLK_MIGRATION_V1_5_TO_V1_6
