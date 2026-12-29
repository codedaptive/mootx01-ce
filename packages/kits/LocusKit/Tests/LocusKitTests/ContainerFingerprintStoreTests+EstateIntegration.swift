// ContainerFingerprintStoreTests+EstateIntegration.swift

import Foundation
import SubstrateTypes
import Testing
@testable import LocusKit

extension ContainerFingerprintStoreTests {
    // MARK: - Estate integration

    @Test("Capture maintains the aggregate across rooms and the wing roll-up")
    func captureMaintainsAggregate() async throws {
        let url = TestStorage.tempURL()
        let estate = try await Estate.create(
            storage: TestStorage.sqlite(url),
            owner: OwnerCredentials(ownerIdentifier: "o"),
            now: TestInstant.now)

        // Two captures into different rooms with distinct operational bits.
        let f1 = CaptureFrame(content: "a", channel: .voiced, room: "r1",
                              latticeAnchor: LatticeAnchor(udcCode: "004"),
                              addedBy: "t", embeddingModelID: "m", kind: .prose)
        let f2 = CaptureFrame(content: "b", channel: .typed, room: "r2",
                              latticeAnchor: LatticeAnchor(udcCode: "004"),
                              addedBy: "t", embeddingModelID: "m", kind: .code)
        let d1 = try await estate.capture(f1, now: Date(timeIntervalSince1970: 1_700_000_000))
        let d2 = try await estate.capture(f2, now: Date(timeIntervalSince1970: 1_700_000_000))

        // Drawer does not carry wing or room, so resolve them from the node tree.
        let names = try await estate.resolveNodeNames(parentNodeIds: [d1.parentNodeId])
        let d1Wing = names[d1.parentNodeId]!.wing

        let room1 = try await estate.containerFP.get(wing: d1Wing, room: "r1")
        // operationalAnd for room1 = -1 & d1.operationalBitmap = d1.operationalBitmap.
        #expect(room1 == ContainerFingerprint(adjective: d1.adjectiveBitmap,
                                              operational: d1.operationalBitmap,
                                              provenance: d1.provenance,
                                              operationalAnd: d1.operationalBitmap))
        let wing = try await estate.containerFP.get(wing: d1Wing, room: "")
        // Wing AND = d1.operationalBitmap & d2.operationalBitmap (AND of all room ANDs).
        #expect(wing == ContainerFingerprint(adjective: d1.adjectiveBitmap | d2.adjectiveBitmap,
                                             operational: d1.operationalBitmap | d2.operationalBitmap,
                                             provenance: d1.provenance | d2.provenance,
                                             operationalAnd: d1.operationalBitmap & d2.operationalBitmap))
    }

    @Test("Estate.open backfills the aggregate from existing rows")
    func openBackfillsAggregate() async throws {
        let url = TestStorage.tempURL()
        let storage = TestStorage.sqlite(url)

        // Seed the manifest via create, then add rows through a bare
        // DrawerStore so the capture OR-in is bypassed and the
        // aggregate starts absent.
        _ = try await Estate.create(storage: storage,
                                    owner: OwnerCredentials(ownerIdentifier: "o"),
                                    now: TestInstant.now)
        // Seed node tree so drawers resolve wing/room at read time.
        let nodeStore = NodeStore(storage: storage)
        let root = try await nodeStore.createRoot(displayName: "Estate", now: Date())
        let wing = try await nodeStore.createNode(displayName: "w", parentId: root.id, now: Date())
        let room = try await nodeStore.createNode(displayName: "r", parentId: wing.id, now: Date())
        let roomNodeId = room.id.uuidString
        let drawerStore = try await DrawerStore(storage: storage, now: TestInstant.now)
        try await drawerStore.addDrawer(drawer(id: "1", adj: 0, op: 1 << 24, prov: 0, parentNodeId: roomNodeId), now: TestInstant.now)
        try await drawerStore.addDrawer(drawer(id: "2", adj: 0, op: 16 << 24, prov: 0, parentNodeId: roomNodeId), now: TestInstant.now)

        // Reopening runs the backfill, making the aggregate cover both.
        let estate = try await Estate.open(
            storage: storage,
            owner: OwnerCredentials(ownerIdentifier: "o"),
            // Temp-dir SQLite counts as durable, so the backend-keyed default
            // would mint into the real login keychain — keep test identities
            // in memory. (These tests assert container-fingerprint behavior, not
            // signing, so a fresh store per open is fine.)
            identityKeyStore: InMemoryEstateIdentityKeyStore(),
            now: TestInstant.now)
        let r = try await estate.containerFP.get(wing: "w", room: "r")
        // drawerValues stores operationalBitmap as-is from the drawer struct.
        // The two drawers have op = (1<<24) and (16<<24); the container fingerprint
        // OR-aggregates them → (1|16)<<24 = 17<<24.
        #expect(r?.operational == (17 << 24))
    }
}
