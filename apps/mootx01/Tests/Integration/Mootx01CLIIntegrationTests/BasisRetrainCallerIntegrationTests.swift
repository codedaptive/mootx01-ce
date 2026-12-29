#if os(macOS)
import Foundation
import GeniusLocusKit
import LocusKit
import PersistenceKit
import PersistenceKitSchemaMigrations
import PersistenceKitSQLite
import Testing
@testable import mootx01

@Suite("Basis retrain caller outcomes", .catalogScope, .quietOutput)
struct BasisRetrainCallerIntegrationTests {
    @Test func drainReportsCompletedBasisRetrain() async throws {
        let (record, _) = try await DrainDutyPassFixture.makeRootRebuildOwed(selector: "estates/drain-basis-outcome")
        let now = Date()
        let storage = try SQLiteStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .sqlite(url: record.databaseURL)))
        let kit = GeniusLocusKit()
        let handle = try await kit.open(storage: storage, owner: OwnerCredentials(ownerIdentifier: "mootx01-user"), now: now)
        try await kit.wireGLKSubstores(for: handle, backingStorage: storage, now: now)
        try #require(try await kit.basisRetrainOwed(for: handle))
        let stderr = CapturedText()
        try await DrainDutyPassFixture.withSubjectRiderOff {
            try await Mootx01Output.$writer.withValue(.init(
                standardOutput: { _ in }, standardError: { stderr.append($0) })) {
                try await DrainCommand.settle(kit: kit, handle: handle, storage: storage,
                    newDatabase: nil, estate: record, encryption: .plaintext, declaration: nil, now: now)
            }
        }
        #expect(stderr.value.split(separator: "\n").contains("mootx01 drain: basis retrain complete"))
        #expect(try await !kit.basisRetrainOwed(for: handle))
        try await kit.close(handle)
        await storage.close()
    }

    @Test(.sharesProcessEnvironment, arguments: [false, true])
    func sscFactsReportsBasisRetrain(basisAlreadyTrained: Bool) async throws {
        let root = try #require(CatalogScope.root)
        let home = root.appendingPathComponent("home", isDirectory: true)
        let directory = root.appendingPathComponent("ssc-basis-outcome", isDirectory: true)
        try FileManager.default.createDirectory(at: home, withIntermediateDirectories: true)
        try FileManager.default.createDirectory(at: directory, withIntermediateDirectories: true)
        let estate = EstateRecord(name: "test", directory: directory, kind: .transient)
        let now = Date(timeIntervalSince1970: 1_800_000_000)
        let configuration = EstateConfiguration(estateID: UUID(), backend: .sqlite(url: estate.databaseURL, busyTimeout: 5.0))
        _ = try await UpgradeCommand.matrixRecordsUpgrade(configuration: configuration,
            identityKeyStore: InMemoryEstateIdentityKeyStore(), admission: mintSchemaUpgradeAdmission(), now: now)
        let storage = try SQLiteStorage(configuration: configuration)
        let kit = GeniusLocusKit()
        let handle = try await kit.open(storage: storage, owner: OwnerCredentials(ownerIdentifier: "mootx01-user"), now: now)
        try await kit.wireGLKSubstores(for: handle, backingStorage: storage, now: now)
        if basisAlreadyTrained {
            // CorpusKit trains nothing over an empty corpus (CorpusContentEngine+TrainSlotsBody.swift) and B-25 keeps a never-trained slot owed, so a drawer goes in first.
            _ = try await kit.capture(handle, CaptureFrame(content: "A circuit analysis note.", channel: .typed,
                room: "facts", latticeAnchor: LatticeAnchor(udcCode: "500"), addedBy: "test",
                embeddingModelID: "test-v1", eventTime: now), now: now)
            try #require(try await kit.reindexCorpus(handle: handle, now: now))
            try #require(try await !kit.basisRetrainOwed(for: handle))
        } else {
            try #require(try await kit.basisRetrainOwed(for: handle))
        }
        try await kit.close(handle)
        await storage.close()
        let file = UpgradeCommand.sscDebtLedger(for: estate).fileURL
        try Data(#"{"owed":{"ssc-facts-backfill":["basis-retrain"]},"version":1}"#.utf8).write(to: file)
        let output = try await MultiEstateMountCLI.capturingOutput {
            try await UpgradeCommand().runSSCFactsBackfill(estate: estate, home: home, now: now)
        }.stdout
        #expect(output.contains("  … ssc facts: resuming the basis retrain an earlier upgrade started"))
        let completed = output.split(separator: "\n").contains {
            $0 == "  ✓ ssc facts: basis retrained" || $0.hasPrefix("  ✓ ssc facts: basis retrained over ")
        }
        if basisAlreadyTrained {
            #expect(!completed)
            #expect(!output.contains("  ⚠ ssc facts: basis retrain degraded"))
            #expect(try UpgradeCommand.sscDebtLedger(for: estate).owed("ssc-facts-backfill") == ["basis-retrain"])
        } else {
            #expect(completed)
            #expect(!FileManager.default.fileExists(atPath: file.path))
        }
    }
}
#endif
