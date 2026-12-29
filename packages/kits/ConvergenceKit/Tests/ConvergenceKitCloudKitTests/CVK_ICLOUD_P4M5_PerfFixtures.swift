// Shared helpers for the perf benchmark suites (Q1, Q2, Q3, Q5); see CVK_ICLOUD_P4M5_PerfTests.swift.

@testable import ConvergenceKitCloudKitTestSupport

import Testing
import Foundation
import CloudKit
import ConvergenceKit
import PersistenceKit
import PersistenceKitInMemory
import SubstrateTypes
@testable import ConvergenceKitCloudKit

// MARK: - Shared helpers

func makeItemsStorage(
    schema: SchemaDeclaration? = nil
) async throws -> any Storage {
    let storage = InMemoryStorage(configuration: EstateConfiguration(
        estateID: UUID(), backend: .inMemory
    ))
    let appSchema = schema ?? SchemaDeclaration(
        kitID: "PerfKit",
        version: 1,
        tables: [
            TableDeclaration(
                name: "items",
                columns: [
                    .uuid("id"),
                    ColumnDeclaration(name: "title", type: .text, nullable: true),
                    ColumnDeclaration(name: "value", type: .int,  nullable: true),
                ],
                primaryKey: ["id"]
            )
        ],
        indices: [],
        migrations: []
    )
    try await storage.open(schema: appSchema)
    try await CKSideSchema.ensure(storage: storage)
    return storage
}

/// Minimal SyncManifest for performance tests (no excludedColumns by default).
private func makeManifest(excludedColumns: Set<String> = []) -> SyncManifest {
    SyncManifest(
        kitID: "PerfKit",
        schemaVersion: 1,
        zoneIdentifier: "CVK-ICLOUD-P4M5",
        tables: [
            SyncedTable(
                name: "items",
                direction: .bidirectional,
                primaryKeyColumn: "id",
                conflictPolicy: .lastWriterWinsByHLC,
                excludedColumns: excludedColumns
            )
        ]
    )
}

/// Enable a CloudKitSyncEngine with a fresh CloudZoneFake injected.
/// Returns both the engine and the fake for post-enable inspection.
func makeEnabledEngine(
    storage: any Storage,
    excludedColumns: Set<String> = []
) async throws -> (CloudKitSyncEngine, CloudZoneFake) {
    let fake = CloudZoneFake()
    let engine = CloudKitSyncEngine(containerIdentifier: nil)
    await engine.stateActor.setTestDatabase(fake)
    let manifest = makeManifest(excludedColumns: excludedColumns)
    try await engine.enable(manifest: manifest, storage: storage)
    return (engine, fake)
}
