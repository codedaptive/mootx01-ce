import Foundation
import PersistenceKit
import Testing
@testable import LocusKit

@Suite("FilterAcceptedFactDerivationsBatch", .scratchDirectory)
struct FilterAcceptedFactDerivationsBatchTests {
    @Test("statement count is independent of facts within one chunk", arguments: [false, true])
    func statementCount(installed: Bool) async throws {
        let fixture = try await BatchFixture.make()
        let drawer = try await fixture.drawer("shared source for batch")
        var facts: [KGFact] = []
        for index in 0..<20 {
            facts.append(try await fixture.fact("fact-\(index)", source: drawer, work: "shared"))
        }
        try await fixture.accept("shared")
        let source = BatchSource(pointers: ["shared": FactDerivationAcceptancePointer(resultID: "result", sourceRevisionDigest: "revision")])
        if installed { _ = await fixture.store.installFactDerivationAcceptanceSource(source) }
        var counts: [Int] = []
        for size in [5, 20] {
            fixture.storage.counter.reset()
            source.counter.reset()
            let input = Array(facts.prefix(size))
            let actual = try await fixture.store.filterAcceptedFactDerivations(input)
            counts.append(fixture.storage.counter.count)
            #expect(actual.map(\.id) == input.map(\.id))
            if installed { #expect(source.counter.count == 1, "size \(size): source calls \(source.counter.count)") }
        }
        #expect(counts[0] == counts[1], "N=5: \(counts[0]); 4N=20: \(counts[1]); installed=\(installed)")
    }

    @Test("mixed facts preserve per-fact semantics and order", arguments: [false, true])
    func mixedParity(installed: Bool) async throws {
        let fixture = try await BatchFixture.make()
        let shared = try await fixture.drawer("shared mixed source")
        let staleDrawer = try await fixture.drawer("source before edit")
        let goneDrawer = try await fixture.drawer("source to delete")
        let legacy = try await fixture.fact("legacy", source: shared, work: nil)
        let orphanMarker = try await fixture.fact("orphan-marker", source: shared, work: nil)
        let accepted = try await fixture.fact("accepted", source: shared, work: "shared")
        let mismatch = try await fixture.fact("mismatch", source: shared, work: "marker-rejected")
        let stale = try await fixture.fact("stale", source: staleDrawer, work: "source-rejected")
        let noPointer = try await fixture.fact("no-pointer", source: shared, work: "absent")
        let gone = try await fixture.fact("gone", source: goneDrawer, work: "shared")
        let missing = try await fixture.fact("missing", source: shared, work: "shared")
        try await fixture.accept("shared")
        try await fixture.update("kg_facts", id: orphanMarker.id, values: ["derivation_result_id": .text("result")])
        try await fixture.update("kg_facts", id: mismatch.id, values: ["derivation_result_id": .text("different")])
        try await fixture.update("drawers", id: staleDrawer.id, values: ["content": .text("source after edit")])
        try await fixture.delete("drawers", id: goneDrawer.id)
        try await fixture.delete("kg_facts", id: missing.id)
        try await fixture.update("drawers", id: shared.id, values: ["id": .text(shared.id.lowercased())])
        let source = BatchSource(pointers: ["shared": FactDerivationAcceptancePointer(resultID: "result", sourceRevisionDigest: "revision")])
        if installed { _ = await fixture.store.installFactDerivationAcceptanceSource(source) }
        let facts = [missing, accepted, mismatch, legacy, gone, noPointer, stale, orphanMarker, accepted]
        let expected = try await fixture.store.perFactOracle(facts, acceptanceSource: installed ? source : nil).map(\.id)
        source.digests.withLock { $0.removeAll() }
        let actual = try await fixture.store.filterAcceptedFactDerivations(facts).map(\.id)
        if installed { #expect(source.digests.withLock { $0 } == ["shared", "absent"]) }
        #expect(expected == ["accepted", "legacy", "accepted"])
        #expect(actual == expected)
        #expect(actual == ["accepted", "legacy", "accepted"])
    }

    @Test("source lookup prefers the fact's exact spelling", arguments: [false, true])
    func preferredSourceRow(installed: Bool) async throws {
        let fixture = try await BatchFixture.make()
        let drawer = try await fixture.drawer("upper copy content")
        let upper = drawer.id.uppercased()
        let lower = drawer.id.lowercased()
        #expect(upper != lower)
        #expect(drawer.id == upper)
        let upperFact = try await fixture.fact("upper-fact", source: drawer, work: "shared", sourceID: upper)
        let lowerFact = try await fixture.fact("lower-fact", source: drawer, work: "shared", sourceID: lower)
        let rows = try await fixture.storage.rowStore.query(table: "drawers", where: .eq(Column(table: "drawers", name: "id"), .text(upper)))
        var copy = try #require(rows.first).values.filter { !$0.key.hasPrefix("g_") }
        copy["id"] = .text(lower)
        copy["content"] = .text("lower copy content")
        _ = try await fixture.storage.rowStore.insert(table: "drawers", values: copy)
        try await fixture.accept("shared")
        let source = BatchSource(pointers: ["shared": FactDerivationAcceptancePointer(resultID: "result", sourceRevisionDigest: "revision")])
        if installed { _ = await fixture.store.installFactDerivationAcceptanceSource(source) }
        let facts = [upperFact, lowerFact]
        let expected = try await fixture.store.perFactOracle(facts, acceptanceSource: installed ? source : nil).map(\.id)
        let actual = try await fixture.store.filterAcceptedFactDerivations(facts).map(\.id)
        #expect(actual == ["upper-fact"])
        #expect(actual == expected)
    }
}
