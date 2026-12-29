import Foundation
import Testing
import GeniusLocusKit
@testable import VaultKit

// Swift never wrote triple IDs into sourceDrawerID; this Rust-shaped estate proves parity, not a Swift legacy estate.
@Suite("Palace legacy triple ID re-import")
struct PalaceLegacyTripleIDReimportTests {
    enum LegacyCase: String, CaseIterable, Sendable {
        case differentObject
        case differentDrawerID
        case keyedTripleAnchoredOnID
        case keyedRowMatchingKeylessTripleID
    }

    @Test func reimportAgainstUnmigratedPreKHShapeFilesZeroDuplicates() async throws {
        let (kit, handle, storage) = try await PalaceLegacyShapeSupport.openEstate()
        let bridge = PalaceBridge(kit: kit)
        let now = PalaceImportTestSupport.fixedNow
        let fixture = PalaceImportTestSupport.fixturePalaceURL

        _ = try await bridge.importPalace(at: fixture, into: handle, now: now)
        try await PalaceLegacyShapeSupport.reshapeToPreKH(kit: kit, handle: handle, storage: storage)
        #expect(try await kit.recallKGFacts(handle).count == 5)

        let second = try await bridge.importPalace(at: fixture, into: handle, now: now)
        #expect(try await kit.recallKGFacts(handle).count == 5)
        #expect(second.itemsSkipped == 2)

        let third = try await bridge.importPalace(at: fixture, into: handle, now: now)
        #expect(try await kit.recallKGFacts(handle).count == 5)
        #expect(third.itemsSkipped == 2)
    }

    @Test(arguments: LegacyCase.allCases)
    func legacyTripleIDReimportCases(_ example: LegacyCase) async throws {
        let (kit, handle, storage) = try await PalaceLegacyShapeSupport.openEstate()
        let bridge = PalaceBridge(kit: kit)
        let now = PalaceImportTestSupport.fixedNow
        let fixture = PalaceImportTestSupport.fixturePalaceURL

        _ = try await bridge.importPalace(at: fixture, into: handle, now: now)
        if example != .keyedRowMatchingKeylessTripleID {
            try await PalaceLegacyShapeSupport.reshapeToPreKH(kit: kit, handle: handle, storage: storage)
        }
        let facts = try await kit.recallKGFacts(handle)
        #expect(facts.count == 5)
        let subject = example == .keyedTripleAnchoredOnID ? "fleet" : "skippy"
        let main = try #require(facts.first { $0.subject == subject && !$0.predicate.hasPrefix("temporal:") })
        switch example {
        case .differentObject:
            try await PalaceLegacyShapeSupport.updateFact(storage: storage, id: main.id, values: [
                "object": .text("different-object")])
        case .differentDrawerID:
            try await PalaceLegacyShapeSupport.updateFact(storage: storage, id: main.id, values: [
                "sourceDrawerID": .text("local-drawer-not-the-id")])
        case .keyedTripleAnchoredOnID:
            try await PalaceLegacyShapeSupport.updateFact(storage: storage, id: main.id, values: [
                "sourceDrawerID": .text("t_fleet_works_with_skippy_0001")])
        case .keyedRowMatchingKeylessTripleID:
            try await PalaceLegacyShapeSupport.updateFact(storage: storage, id: main.id, values: [
                "foreignSourceKey": .text("t_minimal_0002")])
        }

        let second = try await bridge.importPalace(at: fixture, into: handle, now: now)
        let count = try await kit.recallKGFacts(handle).count
        #expect(count == (example == .keyedTripleAnchoredOnID ? 8 : 7))
        #expect(second.itemsSkipped == 1)
    }
}
