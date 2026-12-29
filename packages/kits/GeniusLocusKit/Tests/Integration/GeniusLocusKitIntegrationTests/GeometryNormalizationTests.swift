import Testing
import Foundation
import LocusKit
import PersistenceKit
import PersistenceKitSchemaMigrations
import PersistenceKitSQLite
import GeniusLocusKitSchemaMigrations
import GeniusLocusKitTestSupport
import SQLCipher

@testable import GeniusLocusKit

// MARK: - Tests

// `.serialized` is required by the two tests that set PersistenceKit's
// `_geometryNormalizationTestHookAfterSiblingCreation` (GeometryNormalizationTestHook.swift). That hook
// is a process-global var, not task-local, and it fires for any normalization in the process, so
// those two tests must not overlap each other. They are `siblingHas0600PermissionsWhileItExists`
// (GeometryNormalizationTests+FileAttributes.swift) and `siblingRemovedOnFailureAfterCreation`
// (GeometryNormalizationTests+Park.swift). `.serialized` orders this suite's tests only; it
// does not order them against other suites.
@Suite("GeometryNormalizationCapsule", .serialized, .scratchDirectory)
struct GeometryNormalizationTests {
    let now = Date(timeIntervalSince1970: 1_755_000_000)

    // MARK: - §1 Injected-reserve estate normalizes at first open

    @Test("Injected-reserve estate normalizes through the migration lane; VACUUM succeeds")
    func injectedReserveEstateNormalizesAtFirstOpen() async throws {
        let url = TestScratch.directory
            .appendingPathComponent("glk-geo-injected-\(UUID().uuidString).sqlite3")
        defer {
            for suffix in ["", "-wal", "-shm"] {
                try? FileManager.default.removeItem(atPath: url.path + suffix)
            }
        }

        let (kit, handle, storage) = try await makeGeometryEstate(at: url, rowCount: 5)

        // Precondition: raw fixture has reserve=12 before the lane runs.
        let reserveBefore = try #require(try readReserveBytes(at: url))
        #expect(reserveBefore == 12, "test fixture must have reserve=12 before prepare()")

        try await EstateFormatStore(storage: storage).stamp(.v1_18, now: now)
        _ = try await GLKMigrationCatalog.upgrade(
            kit: kit, handle: handle, admission: mintSchemaUpgradeAdmission(), queue: makeInMemoryQueue(), now: now)

        // The normalized estate has zero reserved bytes per page.
        let reserveAfter = try #require(try readReserveBytes(at: url))
        #expect(reserveAfter == 0, "migration lane must normalize reserve to 0")

        // VACUUM must succeed on the normalized estate.
        let maintenanceReport = try await storage.performMaintenance()
        #expect(maintenanceReport.performed, "VACUUM must run successfully after normalization")
    }

    // MARK: - §4 Idempotence

    @Test("Second normalization run produces no work")
    func idempotenceSecondRunNoRecord() async throws {
        let url = TestScratch.directory
            .appendingPathComponent("glk-geo-idem-\(UUID().uuidString).sqlite3")
        defer {
            for suffix in ["", "-wal", "-shm"] {
                try? FileManager.default.removeItem(atPath: url.path + suffix)
            }
        }

        let (_, _, storage) = try await makeGeometryEstate(at: url, rowCount: 3)
        let first = try await GeometryNormalizationCapsule.run(storage: storage, admission: mintSchemaUpgradeAdmission())
        let second = try await GeometryNormalizationCapsule.run(storage: storage, admission: mintSchemaUpgradeAdmission())
        #expect(first.normalized)
        #expect(!second.normalized)
    }

    // MARK: - §5 Parity

    @Test("Row count in fixture_rows matches original after normalization")
    func rowCountParityAfterNormalization() async throws {
        let url = TestScratch.directory
            .appendingPathComponent("glk-geo-parity-\(UUID().uuidString).sqlite3")
        defer {
            for suffix in ["", "-wal", "-shm"] {
                try? FileManager.default.removeItem(atPath: url.path + suffix)
            }
        }

        let expectedRowCount = 7
        let (_, _, storage) = try await makeGeometryEstate(at: url, rowCount: expectedRowCount)
        _ = try await GeometryNormalizationCapsule.run(storage: storage, admission: mintSchemaUpgradeAdmission())

        // All rows survive the sqlcipher_export swap.
        let rows = try await storage.rowStore.query(
            table: "fixture_rows", where: nil, orderBy: [], limit: nil, offset: nil)
        #expect(rows.count == expectedRowCount, "all \(expectedRowCount) rows must survive normalization")
    }
}
