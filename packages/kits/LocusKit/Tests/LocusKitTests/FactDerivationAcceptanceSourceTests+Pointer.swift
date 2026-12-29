// FactDerivationAcceptanceSourceTests+Pointer.swift

import Foundation
import os
import Testing
import PersistenceKit
import PersistenceKitSQLite
@testable import LocusKit

extension FactDerivationAcceptanceSourceTests {
    // MARK: - 2. The pointer

    @Test("the seam's pointer gives the old read's visible set: only the matching and the legacy fact")
    func pointerSeamAgreesWithTheOldRead() async throws {
        let storage = TestStorage.sqlite(TestStorage.tempURL())
        let estate = try await boundEstate(storage, acceptanceTable: true)
        var facts: [KGFact] = []
        var pointers: [String: FactDerivationAcceptancePointer] = [:]
        /// Binds one fact on its own source and stores `pointer` (when given) for its work key.
        func bound(_ tag: String, pointer: (BoundFact) -> FactDerivationAcceptancePointer?) async throws -> BoundFact {
            let source = try await captureSource(estate, content: "R-305 pointer case \(tag) is recorded.")
            let bound = try await bindFact(tag, object: tag, source: source, estate: estate, storage: storage)
            if let stored = pointer(bound) {
                try await insertPointer(stored, workKeyDigest: bound.context.workKeyDigest, storage: storage)
                pointers[bound.context.workKeyDigest] = stored
            }
            facts.append(bound.fact)
            return bound
        }
        let matching = try await bound("match") { $0.matchingPointer }
        _ = try await bound("other-result") {
            FactDerivationAcceptancePointer(resultID: "r305-result-elsewhere",
                                            sourceRevisionDigest: $0.context.sourceRevisionDigest)
        }
        _ = try await bound("other-revision") {
            FactDerivationAcceptancePointer(resultID: $0.context.resultID,
                                            sourceRevisionDigest: "r305-revision-elsewhere")
        }
        _ = try await bound("no-pointer") { _ in nil }
        let retired = try await bound("retired-source") { $0.matchingPointer }
        // State raw 32 (terminal) is not an extraction source.
        let retiredBits = try #require(try await estate._peekDrawer(id: retired.fact.sourceDrawerID)).adjectiveBitmap
        _ = try await storage.rowStore.update(
            table: "drawers", values: ["adjectiveBitmap": .bitmap((retiredBits & ~Int64(63)) | 32)],
            where: .eq(Column(table: "drawers", name: "id"), .text(retired.fact.sourceDrawerID)))
        let legacySource = try await captureSource(estate, content: "R-305 legacy fact source.")
        let legacy = KGFact(id: "r305-fact-legacy", subject: "ann", predicate: "works_at", object: "legacy",
                            sourceDrawerID: legacySource.id,
                            sourceDigest: FactDerivationBindingStore.digest(legacySource.content), filedAt: filedAt)
        try await estate.store.addKGFact(legacy)
        facts.append(legacy)

        let old = Set(try await estate.store.filterAcceptedFactDerivations(facts).map(\.id))
        await estate.store.installFactDerivationAcceptanceSource(FixedPointerSource(pointers: pointers))
        let seam = Set(try await estate.store.filterAcceptedFactDerivations(facts).map(\.id))

        #expect(seam == old, "seam \(seam.sorted()), old \(old.sorted())")
        #expect(seam == [matching.fact.id, legacy.id], "seam visible \(seam.sorted())")
    }
}
