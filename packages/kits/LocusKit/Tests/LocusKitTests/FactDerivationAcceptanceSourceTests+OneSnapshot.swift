// FactDerivationAcceptanceSourceTests+OneSnapshot.swift

import Foundation
import os
import Testing
import PersistenceKit
import PersistenceKitSQLite
@testable import LocusKit

/// Answers `nil` for every pointer and `false` for the format, counting each call it receives.
private actor RecordingNilSource: FactDerivationAcceptanceSource {
    private(set) var calls = 0

    func carriesBindingProtocolByEstateFormat() async throws -> Bool {
        calls += 1
        return false
    }
    func acceptancePointer(workKeyDigest: String) async throws -> FactDerivationAcceptancePointer? {
        calls += 1
        return nil
    }
}

/// Answers from fixed pointers (format `false`), and on its first pointer call installs
/// `replacement` on `store`, so the swap lands while an operation is awaiting this source.
private actor SwappingSource: FactDerivationAcceptanceSource {
    private let pointers: [String: FactDerivationAcceptancePointer]
    private let store: DrawerStore
    private let replacement: any FactDerivationAcceptanceSource
    private var pointerCalls = 0

    init(pointers: [String: FactDerivationAcceptancePointer], store: DrawerStore,
         replacement: any FactDerivationAcceptanceSource) {
        self.pointers = pointers
        self.store = store
        self.replacement = replacement
    }

    func carriesBindingProtocolByEstateFormat() async throws -> Bool { false }
    func acceptancePointer(workKeyDigest: String) async throws -> FactDerivationAcceptancePointer? {
        pointerCalls += 1
        if pointerCalls == 1 { await store.installFactDerivationAcceptanceSource(replacement) }
        return pointers[workKeyDigest]
    }
}

extension FactDerivationAcceptanceSourceTests {
    // MARK: - 6. One snapshot per operation

    @Test("a source installed mid-operation is not consulted: the filter and the count use their first read throughout")
    func aSourceReplacedMidOperationDoesNotChangeItsAnswer() async throws {
        let storage = TestStorage.sqlite(TestStorage.tempURL())
        let estate = try await boundEstate(storage, acceptanceTable: false)
        let source = try await captureSource(estate, content: "R-305 mid-operation swap source.")
        let first = try await bindFact("swap-a", object: "acme", source: source, estate: estate, storage: storage)
        let second = try await bindFact("swap-b", object: "globex", source: source, estate: estate, storage: storage)
        let pointers = [first.context.workKeyDigest: first.matchingPointer,
                        second.context.workKeyDigest: second.matchingPointer]
        let store = await estate.store

        let filterReplacement = RecordingNilSource()
        await store.installFactDerivationAcceptanceSource(
            SwappingSource(pointers: pointers, store: store, replacement: filterReplacement))
        let visible = Set(try await store.filterAcceptedFactDerivations([first.fact, second.fact]).map(\.id))
        #expect(visible == [first.fact.id, second.fact.id], "filter visible \(visible.sorted())")
        #expect(await filterReplacement.calls == 0, "filter consulted the replacement")
        #expect(await store.hasFactDerivationAcceptanceSource, "filter: a source is installed afterwards")
        // The next operation reads the replacement, so the swap landed during the filter.
        #expect(try await store.filterAcceptedFactDerivations([first.fact]).isEmpty, "after the filter")
        #expect(await filterReplacement.calls > 0, "filter: the replacement was installed mid-operation")

        let countReplacement = RecordingNilSource()
        await store.installFactDerivationAcceptanceSource(
            SwappingSource(pointers: pointers, store: store, replacement: countReplacement))
        #expect(try await store.countStatusKGFacts() == KGFactStatusCounts(active: 2), "countStatusKGFacts")
        #expect(await countReplacement.calls == 0, "count consulted the replacement")
        #expect(await store.hasFactDerivationAcceptanceSource, "count: a source is installed afterwards")
        #expect(try await store.countStatusKGFacts() == KGFactStatusCounts(active: 0), "after the count")
        #expect(await countReplacement.calls > 0, "count: the replacement was installed mid-operation")
    }
}
