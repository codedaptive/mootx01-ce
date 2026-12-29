import Testing
import Foundation
import LocusKit
import GeniusLocusKit
import PersistenceKit
import PersistenceKitInMemory
@testable import VaultKit

extension MemPalaceChromaAdapterTests {
    // MARK: - Bridge entry point

    @Test("importMemPalace: fixture palace lands in an estate, idempotent on re-import")
    func bridgeImport() async throws {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "mempalace-tests")
        let storage = InMemoryStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .inMemory))
        let now = Date(timeIntervalSince1970: 1_765_000_000)
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: now)
        let handle = try await kit.open(storage: storage, owner: owner, now: now)

        let bridge = VaultBridge(kit: kit)

        let first = try await bridge.importMemPalace(
            at: PalaceImportTestSupport.fixturePalaceURL, into: handle, now: now)
        // All 11 notes have non-empty content (I-5 fallbacks hold), so
        // every one captures; the 2 tunnel notes each carry one wikilink.
        #expect(first.drawersWritten == 11)
        #expect(first.drawersUpdated == 0)
        #expect(first.itemsSkipped == 0)
        #expect(first.tunnelsCreated == 2)
        #expect(first.fdcClassified + first.fdcUnclassified == 11)

        // Idempotency: re-importing the same fixture with identical content
        // must not rotate UUIDs or supersede. The content-idempotent guard
        // fires for every lineage → all 11 skipped-unchanged, none updated.
        let second = try await bridge.importMemPalace(
            at: PalaceImportTestSupport.fixturePalaceURL, into: handle, now: now)
        #expect(second.drawersWritten == 0)
        #expect(second.drawersUpdated == 0)
        #expect(second.drawersSkippedUnchanged == 11)
        #expect(second.tunnelsCreated == 0)
    }

    // MARK: - Real-palace integration (guarded)

    // slow: reads the live host palace (tens of thousands of drawer rows); the size is set by the
    // host, so no smaller fixture proves the store counts. If the expected database path is absent,
    // the run reports the test skipped.
    @Test("real ~/.mempalace imports with the expected store counts",
          .enabled(if: Self.livePalaceExists, "needs a live MemPalace palace at ~/.mempalace"))
    func realPalaceIntegration() throws {
        let root = FileManager.default.homeDirectoryForCurrentUser
            .appendingPathComponent(".mempalace")

        let notes = try MemPalaceChromaAdapter().toIR(vaultURL: root)
        var byKind: [String: Int] = [:]
        for note in notes { byKind[note.kind, default: 0] += 1 }

        // Measured against the live palace: 39,777 drawer rows
        // (2,281 of them diary), 7,525 closets, 959 KG entities, 810 KG
        // triples. The palace is live and append-mostly, so the floor is
        // asserted (>=) rather than equality.
        let drawerRows = (byKind["drawer"] ?? 0) + (byKind["diary_entry"] ?? 0)
        #expect(drawerRows >= 39_777)
        #expect(byKind["diary_entry"] ?? 0 >= 2_281)
        #expect(byKind["closet_summary"] ?? 0 >= 7_525)
        #expect(byKind["kg_entity"] ?? 0 >= 959)
        #expect(byKind["kg_triple"] ?? 0 >= 810)
        #expect(byKind["tunnel"] ?? 0 >= 1)

        // Spot-check fidelity invariants over the whole palace: stable
        // keys are unique and every chroma row carries its placement.
        #expect(Set(notes.map(\.stableSourceKey)).count == notes.count)
        for note in notes where ["drawer", "diary_entry", "closet_summary"].contains(note.kind) {
            #expect(note.frontmatter["wing"] != nil)
            #expect(note.frontmatter["room"] != nil)
            #expect(note.frontmatter["filed_at"] != nil)
        }
    }
}
