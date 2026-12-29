// EncryptedPushFixture.swift
//
// The estate fixture for EncryptedValuesPushWiringTests: an engine over a
// CloudZoneFake, enabled with a manifest that declares "secret" encrypted for
// "items" (encryptedManifest) or with no declaration (plainManifest).

@testable import ConvergenceKitCloudKitTestSupport
import Testing
import Foundation
import CloudKit
import ConvergenceKit
import ConvergenceKitCloudKit
import PersistenceKit
import PersistenceKitInMemory
import SubstrateTypes
@testable import ConvergenceKitCloudKit

// MARK: - Manifest with encrypted declaration

/// Estate fixture for encrypted-values push-wiring tests.
/// Uses a manifest that declares "secret" as an encrypted column in "items".
actor EncryptedPushFixture {

    static let encryptedManifest = SyncManifest(
        kitID: "TestKit",
        schemaVersion: 1,
        zoneIdentifier: "EV2-PUSH-WIRING",
        tables: [
            SyncedTable(
                name: "items",
                direction: .bidirectional,
                primaryKeyColumn: "id",
                conflictPolicy: .lastWriterWinsByHLC
            )
        ],
        encryptedContentColumns: ["items": ["secret"]]
    )

    static let plainManifest = SyncManifest(
        kitID: "TestKit",
        schemaVersion: 1,
        zoneIdentifier: "EV2-PUSH-WIRING-PLAIN",
        tables: [
            SyncedTable(
                name: "items",
                direction: .bidirectional,
                primaryKeyColumn: "id",
                conflictPolicy: .lastWriterWinsByHLC
            )
        ]
        // encryptedContentColumns: [:] (default)
    )

    let storage: any Storage
    let engine: CloudKitSyncEngine
    let cloud: CloudZoneFake

    init(storage: any Storage, engine: CloudKitSyncEngine, cloud: CloudZoneFake) {
        self.storage = storage
        self.engine = engine
        self.cloud = cloud
    }

    static func makeStorage() async throws -> any Storage {
        let s = InMemoryStorage(configuration: EstateConfiguration(
            estateID: UUID(),
            backend: .inMemory
        ))
        try await s.open(schema: SchemaDeclaration(
            kitID: "TestKit",
            version: 1,
            tables: [
                TableDeclaration(
                    name: "items",
                    columns: [
                        .uuid("id"),
                        ColumnDeclaration(name: "public", type: .text, nullable: true),
                        ColumnDeclaration(name: "secret", type: .text, nullable: true),
                    ],
                    primaryKey: ["id"]
                )
            ],
            indices: [],
            migrations: []
        ))
        return s
    }

    static func make(manifest: SyncManifest) async throws -> EncryptedPushFixture {
        let storage = try await makeStorage()
        let cloud = CloudZoneFake()
        let engine = CloudKitSyncEngine(containerIdentifier: nil)
        await engine.stateActor.setTestDatabase(cloud)
        try await engine.enable(manifest: manifest, storage: storage)
        return EncryptedPushFixture(storage: storage, engine: engine, cloud: cloud)
    }

    /// Write a row locally and wait for the outbox entry to appear (waitUntil); the
    /// deadline only bounds a failure, which the caller's push count then reports.
    func writeLocal(row: [String: TypedValue]) async throws {
        let before = try await OutboxStore.readBatch(from: storage).count
        _ = try await storage.rowStore.upsert(table: "items", values: row, conflictColumns: ["id"])
        _ = try await waitUntil { [storage] in
            try await OutboxStore.readBatch(from: storage).count > before
        }
    }
}
