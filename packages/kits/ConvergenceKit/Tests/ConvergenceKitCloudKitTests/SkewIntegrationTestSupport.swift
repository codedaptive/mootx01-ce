// SkewIntegrationTestSupport.swift
//
// Storage and cloud seeding shared by SkewIntegrationTests.swift and
// SkewIntegrationTests+Events.swift.

@testable import ConvergenceKitCloudKitTestSupport
import Testing
import Foundation
import CloudKit
import SubstrateTypes
import PersistenceKit
import PersistenceKitInMemory
import ConvergenceKit
@testable import ConvergenceKitCloudKit

// MARK: - Helpers

/// Open InMemoryStorage with the `items` table schema shared by all skew tests.
/// CKSideSchema.ensure is called inside CloudKitStateActor.enable(), so it is
/// NOT called here — that mirrors the production path. The test app schema is
/// version 1; the manifest schemaVersion is supplied separately per test.
func makeSkewStorage() async throws -> any Storage {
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
                columns: [.uuid("id"), .text("title")],
                primaryKey: ["id"]
            )
        ],
        indices: [],
        migrations: []
    ))
    return storage
}

private let testZoneID = CKRecordZone.ID(
    zoneName: "CVK-SKEW-TEST",
    ownerName: CKCurrentUserDefaultName
)

/// Build and seed a CKRecord with the given schemaVersion into a cloud fake.
/// Returns the rowKey used so callers can query the user table afterward.
@discardableResult
func seedRecord(
    into cloud: CloudZoneFake,
    schemaVersion: Int,
    title: String = "Held item"
) async throws -> UUID {
    let rowKey = UUID()
    let hlc = HLC(physicalTime: 5000, logicalCount: 0, nodeID: 1)
    let record = try CKRecordMapping.record(
        from: ["id": .uuid(rowKey), "title": .text(title)],
        table: "items",
        rowKey: rowKey,
        hlc: hlc,
        schemaVersion: schemaVersion,
        kitID: "TestKit",
        zone: testZoneID
    )
    await cloud.seed(record: record)
    return rowKey
}
