// TwoEstateFixture.swift
//
// Two-estate concurrent simulation fixture.
// Provisions two CloudKitSyncEngines over caller-owned Storage instances
// and a shared CloudZoneFake that acts as the common "cloud".
//
// Injection pattern:
//   CloudKitStateActor._testDatabase is set (via setTestDatabase in
//   CloudKitStateActor+TwoEstateFixture.swift) BEFORE enable() is called on each
//   engine. enable() then uses the injected fake instead of resolving
//   container.privateCloudDatabase.
//
// Over 150 lines because the actor keeps its stored estates, init, setup, factory and
// default manifest and schema together; writes, convergence rounds and reads are in its
// +WriteLocal, +Convergence and +Inspection extensions.

import Foundation
import CloudKit
import Testing
import ConvergenceKit
import PersistenceKit
import PersistenceKitInMemory
import SubstrateTypes
@testable import ConvergenceKitCloudKit

// MARK: - TwoEstateFixture

/// Sendable actor coordinating two real CloudKit engines over one in-process cloud.
///
/// Each estate uses the caller's already-open `Storage` and its own manifest. Both
/// engines use the same `CloudZoneFake`, without resolving a live iCloud container.
/// Call `setUp()` once, then use the write, transport and query helpers. For explicit
/// transport or fault scripts, call `detachAutomaticPush()` immediately after setup
/// and before writing or arming faults. Disable both engines when the test finishes.
public actor TwoEstateFixture {

    // MARK: - Manifest and schema

    /// Default manifest: `TestKit`, schema 1, bidirectional LWW `items` in `CVK-ICLOUD-P4`.
    public static let manifest = SyncManifest(
        kitID: "TestKit",
        schemaVersion: 1,
        zoneIdentifier: "CVK-ICLOUD-P4",
        tables: [
            SyncedTable(
                name: "items",
                direction: .bidirectional,
                primaryKeyColumn: "id",
                conflictPolicy: .lastWriterWinsByHLC
            )
        ]
    )

    /// CloudKit zone ID for the default manifest, not for caller-supplied manifests.
    public static let zoneID = CKRecordZone.ID(
        zoneName: manifest.zoneIdentifier,
        ownerName: CKCurrentUserDefaultName
    )

    /// Open a fresh in-memory estate with the default `items(id, title, value)` schema.
    /// Engine setup ensures its sync side tables; this helper opens only the app schema.
    public static func makeStorage() async throws -> any Storage {
        let storage = InMemoryStorage(configuration: EstateConfiguration(
            estateID: UUID(),
            backend: .inMemory
        ))
        try await storage.open(schema: SchemaDeclaration(
            kitID: "TestKit",
            version: 1,
            tables: [
                TableDeclaration(
                    name: "items",
                    columns: [
                        .uuid("id"),
                        ColumnDeclaration(name: "title",  type: .text, nullable: true),
                        ColumnDeclaration(name: "value",  type: .int,  nullable: true),
                    ],
                    primaryKey: ["id"]
                )
            ],
            indices: [],
            migrations: []
        ))
        return storage
    }

    // MARK: - Estates

    /// Manifest passed to estate A's engine during setup.
    public let manifestA: SyncManifest
    /// Manifest passed to estate B's engine during setup.
    public let manifestB: SyncManifest
    /// Shared in-process database used by both estates.
    public let cloud: CloudZoneFake
    /// Estate A's setup-created engine, available for explicit push, pull and disable.
    public let engineA: CloudKitSyncEngine
    /// Caller-owned storage used by estate A, including any caller-supplied wrappers.
    public let storageA: any Storage
    /// Estate B's setup-created engine, available for explicit push, pull and disable.
    public let engineB: CloudKitSyncEngine
    /// Caller-owned storage used by estate B, including any caller-supplied wrappers.
    public let storageB: any Storage

    // MARK: - Init and setUp

    /// Create two engines over the caller's open storages, shared fake and manifests.
    /// Defaults use `manifest`; supply each estate's manifest for a custom schema.
    /// Call `setUp()` to inject the supplied fake and enable both engines.
    public init(storageA: any Storage, storageB: any Storage, cloud: CloudZoneFake,
         manifestA: SyncManifest = TwoEstateFixture.manifest,
         manifestB: SyncManifest = TwoEstateFixture.manifest) {
        self.manifestA = manifestA
        self.manifestB = manifestB
        self.cloud = cloud
        self.storageA = storageA
        self.storageB = storageB
        // Both engines use nil containerIdentifier — the real container is never
        // resolved because _testDatabase overrides it before enable().
        self.engineA = CloudKitSyncEngine(containerIdentifier: nil)
        self.engineB = CloudKitSyncEngine(containerIdentifier: nil)
    }

    /// Inject the shared fake and enable both engines with their respective manifests.
    /// Keeps the engines' automatic outbox-drain pushes enabled.
    public func setUp() async throws {
        // Inject the fake BEFORE enable() so enable()'s `let db = _testDatabase ?? ...`
        // picks up the fake instead of resolving the real container.
        await engineA.stateActor.setTestDatabase(cloud)
        try await engineA.enable(manifest: manifestA, storage: storageA)

        await engineB.stateActor.setTestDatabase(cloud)
        try await engineB.enable(manifest: manifestB, storage: storageB)
    }

    /// Detach setup-created automatic outbox-drain pushes from both fixture engines.
    ///
    /// Call immediately after `setUp()`, before writes or fault injection, so faults
    /// are consumed by explicit transport rather than background pushes. Repeated
    /// calls are harmless. This does not cancel arbitrary concurrent pushes or
    /// act on replacement engines returned by `restartEngine(_:storage:)`.
    public func detachAutomaticPush() async {
        await engineA.stateActor.detachDrainDebouncer()
        await engineB.stateActor.detachDrainDebouncer()
    }

    // MARK: - Convenience factory

    /// Build and enable a fixture with two default in-memory estates and a new fake.
    /// Automatic pushes remain enabled until `detachAutomaticPush()` is called.
    public static func make() async throws -> TwoEstateFixture {
        let storageA = try await makeStorage()
        let storageB = try await makeStorage()
        let cloud    = CloudZoneFake()
        let fixture  = TwoEstateFixture(storageA: storageA, storageB: storageB, cloud: cloud)
        try await fixture.setUp()
        return fixture
    }
}
