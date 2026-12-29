import Foundation
import GeniusLocusKitTestSupport
import IntellectusLib
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import Testing
@testable import GeniusLocusKit

@Suite("Open close window")
struct OpenCloseWindowTests {
    @Test("open refuses when close finishes during its noun count")
    func openRefusesAfterCloseDuringNounCount() async throws {
        try await withIntellectusLock {
            let kit = GeniusLocusKit()
            let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
            let owner = OwnerCredentials(ownerIdentifier: "open-close-window")
            let keys = InMemoryEstateIdentityKeyStore()
            let estate = try await LocusKit.Estate.create(storage: storage, owner: owner, now: factOffNow)
            let estateID = try #require(UUID(uuidString: try await estate.manifest.estateUUID))
            let gate = DrawerReadGate()
            let sink = MountedGateSink(estateID: estateID.uuidString, gate: gate)
            Intellectus.install(sink: sink)
            Intellectus.setEnabled(true)
            defer {
                gate.release()
                Intellectus.setEnabled(false)
                Intellectus.install(sink: NoOpSink.shared)
            }
            let gated = DrawerReadGateStorage(base: storage, gate: gate)
            let opening = Task { try await kit.open(storage: gated, owner: owner, identityKeyStore: keys, now: factOffNow) }
            var parks = gate.parked.makeAsyncIterator()
            _ = await parks.next()
            let handle = try #require(await kit.registry.keys.first { $0.estateUUID == estateID })
            try await kit.close(handle)
            gate.release()

            await #expect(throws: GeniusLocusKitError.estateNotOpen(estateUUID: estateID)) {
                _ = try await opening.value
            }
            #expect(await kit.registry[handle] == nil)
            #expect(await kit.nodeTopologyProviders[handle] == nil)
            #expect(await kit.mountStates[handle] == nil)
            #expect(sink.samples.metrics(named: "geniuslocus.estate.noun_count", estateID: estateID).isEmpty)

            let reopened = try await kit.open(storage: storage, owner: owner, identityKeyStore: keys, now: factOffNow)
            #expect(reopened == handle)
            try await kit.close(reopened)
        }
    }
}
