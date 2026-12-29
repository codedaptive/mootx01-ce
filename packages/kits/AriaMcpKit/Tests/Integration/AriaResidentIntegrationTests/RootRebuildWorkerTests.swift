import Foundation
import Testing
import AriaResidentTestSupport
import GeniusLocusKit
import GeniusLocusKitSchemaMigrations
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
@testable import AriaResident

private struct NotANewEstateDatabase: Error {
    let state: EstateDatabaseState
}

@Suite(.timeLimit(.minutes(1)))
struct RootRebuildWorkerTests {
    @Test func serveAnswersWhileRootRebuildOwedThenWorkerClearsFlag() async throws {
        let now = Date(timeIntervalSince1970: 1_700_000_000)
        let owner = OwnerCredentials(ownerIdentifier: "root-rebuild-worker-tests")
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        let state = try await EstateDatabaseClassifier.classify(storage: storage)
        guard case .new(let newDatabase) = state else { throw NotANewEstateDatabase(state: state) }
        let estate = try await LocusKit.Estate.create(storage: storage, owner: owner, now: now)
        try await estate.setMeta(key: "merkle_rollup_pending", value: "1")
        let kit = GeniusLocusKit()
        let handle = try await kit.open(storage: storage, owner: owner,
                                        identityKeyStore: InMemoryEstateIdentityKeyStore(), now: now)
        _ = try await GLKMigrationCatalog.createCurrentLayout(
            kit: kit, handle: handle, newDatabase: newDatabase, now: now)
        try await kit.wireGLKSubstores(for: handle, backingStorage: storage, now: now)
        var config = makeHostConfig(.caller, dutyCadenceSeconds: 1)
        config.fastCadenceSeconds = 1
        config.slowDutySeconds = 1
        let host = EstateHost(kit: kit, handle: handle, config: config)
        kit.foregroundGate.enter()
        try await host.start()
        #expect(try await kit.meta(in: handle, key: "merkle_rollup_pending") == "1")
        kit.foregroundGate.leave()
        try await EstateHostTests().waitUntil(timeout: .seconds(20)) {
            (try? await kit.meta(in: handle, key: "merkle_rollup_pending")) == "0"
        }
        #expect(try await kit.meta(in: handle, key: "merkle_rollup_pending") == "0")
        _ = await host.stop()
    }
}
