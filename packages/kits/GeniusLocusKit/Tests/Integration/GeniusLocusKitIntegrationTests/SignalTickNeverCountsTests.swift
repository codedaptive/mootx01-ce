import Foundation
import GeniusLocusKitSchemaMigrations
import GeniusLocusKitTestSupport
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import Testing
@_spi(Testing) @testable import GeniusLocusKit

@Suite("Signal tick: duties queue from the folded census, never from a count")
struct SignalTickNeverCountsTests {
    private func openEstate() async throws -> (GeniusLocusKit, EstateHandle) {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "duty-census-tests")
        let config = EstateConfiguration(estateID: UUID(), backend: .inMemory)
        let storage = InMemoryStorage(configuration: config)
        let params = EstateProvisionParams(
            estateName: "Duty Census Test Estate", kind: .glk, zoomWindowLow: 1, zoomWindowHigh: 10,
            frameworkProfile: "KnowledgeWork", syncMode: .none, lifetime: .ephemeral)
        let handle = try await kit.provision(newDatabase: try await newEstateDatabase(storage), storage: storage, owner: owner, params: params,
                                             embeddingModels: [.deterministic], now: fixedReferenceTime)
        try await kit.permitFactExtractionForTesting(for: handle, now: Date(timeIntervalSince1970: 1_700_000_000))
        return (kit, handle)
    }

    @Test("the signal tick folds the audit log and never counts: a failing count does not surface")
    func signalTickFoldsAndNeverCounts() async throws {
        let (kit, handle) = try await openEstate()
        let t0 = Date(timeIntervalSince1970: 1_800_000_000)
        _ = try await kit.registerStandingSignal(
            SignalSpec(name: "idle", trigger: .interval(seconds: 3_600), emit: { _ in [] }), in: handle, now: t0)
        for kind in DutyKind.allCases { _ = try await kit.dutyDebt(kind, in: handle, now: t0) }
        let counted = try #require(await kit.dutyCensusByHandle[handle])
        _ = try await kit.capture(handle, CaptureFrame(
            content: "Project Falcon status note: the deploy target is the staging cluster.", channel: .typed,
            room: "duty-census", latticeAnchor: LatticeAnchor.udc("000"), addedBy: "duty-census-tests",
            embeddingModelID: "minilm-v6"), now: t0.addingTimeInterval(1))
        let storage = try #require(await kit.storages[handle])
        try await storage.migrate(to: SchemaDeclaration(
            kitID: "duty-census-count-failure", version: 1, tables: [],
            migrations: [Migration(fromVersion: 0, toVersion: 1, operations: [.dropTable(name: "container_fingerprints")])]))
        try await kit.signalTick(in: handle, now: t0.addingTimeInterval(2))
        let ticked = try #require(await kit.dutyCensusByHandle[handle])
        #expect(ticked.cursor != counted.cursor)
        #expect(ticked.dirty == Set(DutyKind.allCases))
        #expect(ticked.counts == counted.counts)
        try await kit.close(handle)
    }
}
