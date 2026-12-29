// CrossSpellingIDBindingTests+FactSources.swift: fact-source and fact-successor reads follow every spelling under the live ceiling.

import Testing
import Foundation
import GeniusLocusKit
@testable import LocusKit // @testable: Estate.store, DrawerStore.addDrawer and Estate.addTunnel are internal
import PersistenceKit
import PersistenceKitInMemory
@testable import AriaMCP

extension CrossSpellingIDBindingTests {

    // MARK: - Fact source and successor reads follow every spelling

    @Test func factSearchResolvesASourceSpelledUnlikeItsMemory() async throws {
        let h = try await makeHarness("fact-source")
        let stored = try await plantRustSpelled(Self.idA, content: "fact source", in: h)
        try await plantFact(sourceID: Self.idA.uuidString, in: h)
        #expect(Self.idA.uuidString != stored, "fixture: fact source text differs from its stored drawer")

        let result = try await factSearch(in: h)
        let rows = data(result)?["facts"]?.arrayValue ?? []
        #expect(rows.count == 1, "the fact's cross-spelled source must resolve; got: \(result)")
        let row = try #require(rows.first?.objectValue)
        #expect(row["source_memory_id"]?.stringValue == stored)
        #expect(row["source_state"]?.stringValue == "active")

        let source = try await storedDrawer(stored, in: h)
        try await setSourceBitmap(stored, bitmap: (source.adjectiveBitmap & ~(63 << 6))
            | (Int64(AdjectiveSensitivity.restricted.rawValue) << 6), in: h)
        let hidden = try await factSearch(in: h)
        #expect(data(hidden)?["facts"]?.arrayValue?.isEmpty == true,
                "resolving another spelling must not bypass the live source ceiling; got: \(hidden)")
    }

    /// The fact names its source in the stored spelling, isolating successor
    /// edge and endpoint reads from the fact-source gate.
    private func factSearchWithSuccessor(from: String, to: String) async throws {
        let h = try await makeHarness("fact-successor")
        let a = try await plantRustSpelled(Self.idA, content: "superseded fact source", in: h)
        let b = try await plantRustSpelled(Self.idB, content: "visible successor", in: h)
        let source = try await storedDrawer(a, in: h)
        try await setSourceBitmap(a, bitmap: (source.adjectiveBitmap & ~63) | Int64(State.superseded.rawValue), in: h)
        #expect(try await storedDrawer(a, in: h).state == .superseded)
        try await plantFact(sourceID: a, in: h)
        try await h.estate.addTunnel(tunnel(from: from, to: to, lifecycle: .active, kind: .supersedes))

        let result = try await factSearch(in: h)
        let rows = data(result)?["facts"]?.arrayValue ?? []
        #expect(rows.count == 1, "the visible predecessor fact must remain; got: \(result)")
        let row = try #require(rows.first?.objectValue)
        #expect(row["source_state"]?.stringValue == "superseded")
        #expect(row["source_superseded_by"] == .array([.string(b)]),
                "the successor must resolve across endpoint spellings; got: \(result)")

        let successor = try await storedDrawer(b, in: h)
        try await setSourceBitmap(b, bitmap: (successor.adjectiveBitmap & ~(63 << 6))
            | (Int64(AdjectiveSensitivity.restricted.rawValue) << 6), in: h)
        let hidden = try await factSearch(in: h)
        let hiddenRows = data(hidden)?["facts"]?.arrayValue ?? []
        #expect(hiddenRows.count == 1)
        #expect(hiddenRows.first?.objectValue?["source_superseded_by"] == .array([]),
                "a cross-spelled successor above the live ceiling must not leak; got: \(hidden)")
    }

    @Test func factSearchProjectsASuccessorSpelledUnlikeItsMemory() async throws {
        try await factSearchWithSuccessor(from: Self.idB.uuidString, to: Self.idA.uuidString.lowercased())
    }

    @Test func factSearchFollowsASuccessorEdgeSpelledUnlikeItsSource() async throws {
        try await factSearchWithSuccessor(from: Self.idB.uuidString.lowercased(), to: Self.idA.uuidString)
    }
}
