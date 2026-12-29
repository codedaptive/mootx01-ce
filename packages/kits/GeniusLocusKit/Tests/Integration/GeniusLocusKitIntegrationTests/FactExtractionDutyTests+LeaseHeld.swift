import FactExtractionKit
import FactExtractionKitProviders
import Foundation
import GeniusLocusKitSchemaMigrations
import GeniusLocusKitTestSupport
import LocusKit
import PersistenceKit
import PersistenceKitSQLite
import QueueKit
import Testing
@_spi(Testing) @testable import GeniusLocusKit

extension FactExtractionDutyTests {
    enum LeaseHeldRow: String, CaseIterable, Sendable, CustomTestStringConvertible {
        case nothingPreparable, workLeaseHeldElsewhere
        var testDescription: String { rawValue }
    }

    @Test("a fact-extraction drain that prepares no batch reports leaseHeld only while another holder has the work lease",
          arguments: LeaseHeldRow.allCases)
    func drainReportsLeaseHeldOnlyForALiveHolder(_ row: LeaseHeldRow) async throws {
        let root = FileManager.default.temporaryDirectory.appendingPathComponent("lease-held-duty-\(UUID().uuidString)")
        try FileManager.default.createDirectory(at: root, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: root) }
        let url = root.appendingPathComponent("estate.sqlite")
        let newDatabase = try newEstateDatabase(at: url)
        let storage = try SQLiteStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .sqlite(url: url)))
        let credentials = OwnerCredentials(ownerIdentifier: "lease-held-duty")
        _ = try await LocusKit.Estate.create(storage: storage, owner: credentials, now: now)
        let kit = GeniusLocusKit()
        let handle = try await kit.open(storage: storage, owner: credentials,
            identityKeyStore: InMemoryEstateIdentityKeyStore(), now: now)
        _ = try await GLKMigrationCatalog.createCurrentLayout(kit: kit, handle: handle, newDatabase: newDatabase, now: now)
        try await kit.permitFactExtractionForTesting(for: handle, now: now)
        _ = try await capture(kit, handle, content: "Jack's birthday is June 20th.")
        _ = try await kit.activateFactExtractor(ClosureFactExtractor(spec: spec()) { _ in
            throw FactExtractionError.unavailable("no batch is prepared, so no source reaches the model")
        }, recipeID: "lease-held", for: handle)
        var limits = DutyLimits()
        if row == .nothingPreparable { limits.factExtractionBatch = 0 }
        await kit.configureDutyLimits(limits, for: handle)
        let holder = DrainLease(directory: root, stream: DutyKind.factExtraction.streamID.rawValue,
                                instanceToken: "foreign-holder")
        if row == .workLeaseHeldElsewhere { try #require(holder.tryAcquire(now: Date())) }
        let report = try await kit.drainDuty(.factExtraction, in: handle, now: now)
        holder.release()
        #expect(report.jobsRun == 0 && report.remainingDebt == 1)
        #expect(report.leaseHeld == (row == .workLeaseHeldElsewhere))
        try await kit.close(handle)
    }
}
