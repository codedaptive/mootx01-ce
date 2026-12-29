// BranchAndLineageLookupTests.swift
// Branch handle and lineage occupancy lookups through GeniusLocusKit.

import Testing
import Foundation
import AriaLexiconLib
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
@testable import GeniusLocusKit

@Suite("Branch and lineage lookup", .serialized)
struct BranchAndLineageLookupTests {
    private let now = Date(timeIntervalSince1970: 1_700_000_000)

    private func open() async throws -> (GeniusLocusKit, EstateHandle) {
        let kit = GeniusLocusKit()
        let storage = InMemoryStorage(configuration: .init(estateID: UUID(), backend: .inMemory))
        let owner = OwnerCredentials(ownerIdentifier: "step4-contract")
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: now)
        let handle = try await kit.open(storage: storage, owner: owner,
            identityKeyStore: InMemoryEstateIdentityKeyStore(), now: now)
        return (kit, handle)
    }

    private func capture(_ kit: GeniusLocusKit, _ handle: EstateHandle, _ text: String) async throws -> Drawer {
        try await kit.capture(handle, CaptureFrame(content: text, channel: .typed, room: "contracts",
            latticeAnchor: .udc("000"), addedBy: "test", embeddingModelID: "test", eventTime: now), now: now)
    }

    @Test func branchHandleForAnUnknownIDIsNil() async {
        #expect(await GeniusLocusKit().branchHandle(for: UUID()) == nil)
    }

    @Test func occupiedLineageIDsOnAnOpenHandleReturnsStoreOccupancy() async throws {
        let (kit, handle) = try await open()
        let first = try await capture(kit, handle, "one")
        let second = try await capture(kit, handle, "two")
        let result = try await kit.occupiedLineageIDs(handle, among: [first.lineageID, second.lineageID, UUID()])
        #expect(result.lineageIDs == [first.lineageID, second.lineageID])
        #expect(result.rowsRead == 2)
    }

    @Test func occupiedLineageIDsOnAStaleHandleRaisesEstateNotOpen() async throws {
        let (kit, handle) = try await open()
        try await kit.close(handle)
        let error = await #expect(throws: GeniusLocusKitError.self) {
            try await kit.occupiedLineageIDs(handle, among: [UUID()])
        }
        guard case .estateNotOpen? = error else {
            Issue.record("expected estateNotOpen, got \(String(describing: error))")
            return
        }
    }

}
