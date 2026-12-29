import Foundation
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import Testing

@Suite(.scratchDirectory)
struct EstateOpenRebuildTimeTests {
    @Test(arguments: [false, true])
    func openRebuildsFingerprintsAtManifestTime(frozen: Bool) async throws {
        let storage = TestStorage.sqlite(TestStorage.tempURL())
        let owner = OwnerCredentials(ownerIdentifier: "rebuild-time-test")
        let now = Date(timeIntervalSince1970: 1_700_000_000)
        let live = try await Estate.create(storage: storage, owner: owner, now: now)
        let drawer = try await live.capture(CaptureFrame(
            content: "fingerprint candidate", channel: .typed, room: "room",
            latticeAnchor: LatticeAnchor(udcCode: "004"), addedBy: "test",
            embeddingModelID: "test", kind: .prose
        ), now: now)
        let names = try await live.resolveNodeNames(parentNodeIds: [drawer.parentNodeId])
        let wing = try #require(names[drawer.parentNodeId]?.wing)
        try await DrawerStore(storage: storage, now: now).setMeta(
            key: "last_modified", value: "2026-06-12T18:02:48.000Z"
        )

        let memory = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        _ = try await Estate.open(
            storage: storage, owner: owner, identityKeyStore: InMemoryEstateIdentityKeyStore(),
            federate: frozen, frozen: frozen, fingerprintStorage: frozen ? memory : nil, now: now
        )
        let aggregateStorage: any Storage = frozen ? memory : storage
        let rows = try await aggregateStorage.rowStore.query(
            table: "container_fingerprints", where: nil, orderBy: [], limit: nil, offset: nil
        )
        #expect(rows.contains { $0["wing"] == .text(wing) && $0["room"] == .text("room") })
        #expect(rows.contains { $0["wing"] == .text(wing) && $0["room"] == .text("") })
        for row in rows {
            // 1_781_287_368 is the manifest last_modified 2026-06-12T18:02:48.000Z.
            #expect(row["updatedAt"] == .timestamp(Date(timeIntervalSince1970: 1_781_287_368)))
        }
    }
}
