// CrossSpellingIDBindingTests+LensBoundary.swift: lens hydration across spellings, duplicate-copy selection and unreadable-endpoint refusals.

import Testing
import Foundation
import GeniusLocusKit
@testable import LocusKit // @testable: Estate.store, DrawerStore.addDrawer and Estate.addTunnel are internal
import PersistenceKit
import PersistenceKitInMemory
import ServingLib
@testable import AriaMCP

extension CrossSpellingIDBindingTests {

    // MARK: - Lens boundary and duplicate-copy regressions

    private func lensFixture(duplicate: Bool) async throws -> TestHarness {
        let h = try await makeHarness("lens-id")
        let a = try await plantRustSpelled(Self.idA, content: "lens anchor", in: h)
        let b = try await plantRustSpelled(Self.idB, content: "lens target", in: h)
        try await setDrawerValue(b, column: "eventTime", value: .timestamp(Self.upperEvent), in: h)
        if duplicate {
            try await plantDuplicate(Self.idB, template: b, in: h)
            try await setDrawerValue(b, column: "eventTime", value: .timestamp(Self.upperEvent.addingTimeInterval(1)), in: h)
        }
        #expect(a != Self.idA.uuidString && b != Self.idB.uuidString)
        // Graph endpoint text differs from the lowercase stored drawers.
        try await h.estate.addTunnel(tunnel(from: Self.idA.uuidString, to: Self.idB.uuidString, lifecycle: .active))
        return h
    }

    private func graphLens(_ tool: String, in h: TestHarness) async throws -> JSONValue {
        var arguments: [String: JSONValue] = ["wing": .string("xspell"),
            "start_date": .string("2020-01-01T00:00:00Z"), "end_date": .string("2100-01-01T00:00:00Z")]
        if tool == "moot_lens_free_association" { arguments["seed_memory_id"] = .string(Self.idA.uuidString) }
        let result = try await call(tool, arguments, in: h)
        #expect(!isError(result), "lens must succeed; got: \(result)")
        return result
    }

    private func namedRow(_ rows: [JSONValue], key: String, id: UUID) throws -> [String: JSONValue] {
        let row = try #require(rows.compactMap(\.objectValue).first { $0[key]?.stringValue?.lowercased() == id.uuidString.lowercased() },
                               "missing \(id) in \(rows)")
        #expect(row[key]?.stringValue == id.uuidString.lowercased(), "UUIDs on the wire remain canonical lowercase")
        return row
    }

    @Test func lensKeystonesHydratesCrossSpelledEndpointsWithAWindow() async throws {
        let h = try await lensFixture(duplicate: false)
        let result = try await graphLens("moot_lens_keystones", in: h)
        let row = try namedRow(data(result)?["keystones"]?.arrayValue ?? [], key: "id", id: Self.idB)
        #expect(row["eventTime"]?.stringValue != nil, "target must hydrate; got: \(result)")
    }

    @Test func lensConstellationHydratesCrossSpelledEndpointsWithAWindow() async throws {
        let h = try await lensFixture(duplicate: false)
        let result = try await graphLens("moot_lens_constellation", in: h)
        let ids = (data(result)?["communities"]?.arrayValue ?? []).flatMap { $0.arrayValue ?? [] }
        #expect(ids.contains { $0.stringValue?.lowercased() == Self.idB.uuidString.lowercased() },
                "the encompassing window must retain the target; got: \(result)")
    }

    @Test func lensFreeAssociationHydratesCrossSpelledEndpointsWithAWindow() async throws {
        let h = try await lensFixture(duplicate: false)
        let result = try await graphLens("moot_lens_free_association", in: h)
        let row = try namedRow(data(result)?["associations"]?.arrayValue ?? [], key: "drawerID", id: Self.idB)
        #expect(row["eventTime"]?.stringValue != nil, "target must hydrate; got: \(result)")
    }

    @Test func lensHydrationChoosesTheLexicographicallyFirstAdmittedCopy() async throws {
        let h = try await lensFixture(duplicate: true)
        let result = try await graphLens("moot_lens_free_association", in: h)
        let row = try namedRow(data(result)?["associations"]?.arrayValue ?? [], key: "drawerID", id: Self.idB)
        #expect(row["eventTime"] == .string(ResultComposer.iso8601(Self.upperEvent)),
                "the uppercase stored copy sorts first; got: \(result)")
    }

    @Test func trustHydrationChoosesTheLexicographicallyFirstAdmittedCopy() async throws {
        let h = try await lensFixture(duplicate: true)
        let result = try await call("moot_lens_trust_synthesis", ["limit": .integer(20)], in: h)
        #expect(!isError(result), "trust must succeed; got: \(result)")
        let rows = data(result)?["rankedIDs"]?.arrayValue ?? []
        let target = try namedRow(rows, key: "id", id: Self.idB)
        #expect(target["eventTime"] == .string(ResultComposer.iso8601(Self.upperEvent)))
        for row in rows.compactMap(\.objectValue) where row["id"]?.stringValue?.lowercased() == Self.idB.uuidString.lowercased() {
            #expect(row["eventTime"] == target["eventTime"], "one shared copy selection; got: \(result)")
        }
    }

    @Test func lensSuccessorsResolvesAnAnchorAndLinkStoredInTheOtherPortsSpelling() async throws {
        let h = try await makeHarness("successor-boundary")
        let a = try await plantRustSpelled(Self.idA, content: "successor anchor", in: h)
        let b = try await plantRustSpelled(Self.idB, content: "successor target", in: h)
        let link = try await call("moot_link_memories", ["from_id": .string(Self.idA.uuidString),
            "to_id": .string(Self.idB.uuidString), "relationship": .string("references")], in: h)
        #expect(!isError(link), "link must succeed; got: \(link)")
        let edge = try #require(try await h.kit.allTunnels(in: h.handle).first { $0.sourceDrawerId == a && $0.targetDrawerId == b })
        let result = try await call("moot_lens_successors", ["wing": .string(edge.sourceWing),
            "anchor_memory_id": .string(Self.idA.uuidString)], in: h)
        #expect(!isError(result), "successors must succeed; got: \(result)")
        let row = try namedRow(data(result)?["successors"]?.arrayValue ?? [], key: "id", id: Self.idB)
        #expect(row["weight"] == .integer(1), "the existing recipe counts one link")
    }

    @Test func lensSuccessorsHydratesACrossSpelledTargetWithAWindow() async throws {
        let h = try await makeHarness("successor-hydration")
        let a = try await plantRustSpelled(Self.idA, content: "successor anchor", in: h)
        try await plantRustSpelled(Self.idB, content: "successor target", in: h)
        try await h.estate.addTunnel(tunnel(from: a, to: Self.idB.uuidString, lifecycle: .active))
        let result = try await call("moot_lens_successors", ["wing": .string("xspell"), "anchor_memory_id": .string(a),
            "start_date": .string("2020-01-01T00:00:00Z"), "end_date": .string("2100-01-01T00:00:00Z")], in: h)
        #expect(!isError(result), "successors must succeed; got: \(result)")
        let row = try namedRow(data(result)?["successors"]?.arrayValue ?? [], key: "id", id: Self.idB)
        #expect(row["eventTime"]?.stringValue != nil, "target must hydrate; got: \(result)")
    }

    @Test func lensSuccessorsPreservesTraversalWhenTheAnchorIsMissing() async throws {
        let h = try await makeHarness("successor-missing")
        let b = try await plantRustSpelled(Self.idB, content: "orphan edge target", in: h)
        let missing = "f6a7b8c9-d0e1-4f2a-9b3c-5d6e7f8091a2"
        try await h.estate.addTunnel(tunnel(from: missing, to: b, lifecycle: .active))
        let result = try await call("moot_lens_successors", ["wing": .string("xspell"), "anchor_memory_id": .string(missing)], in: h)
        #expect(!isError(result), "missing anchor keeps recipe semantics; got: \(result)")
        #expect(data(result)?["successors"]?.arrayValue?.count == 1)
    }

    @Test func lensSuccessorsRefusesAnUnreadableAnchor() async throws {
        let h = try await makeHarness("successor-unreadable")
        let a = try await plantRustSpelled(Self.idA, content: "unreadable anchor", in: h)
        let b = try await plantRustSpelled(Self.idB, content: "successor target", in: h)
        try await h.estate.addTunnel(tunnel(from: a, to: b, lifecycle: .active))
        try await setDrawerValue(a, column: "lineageID", value: .text("not-a-lineage-uuid"), in: h)
        await #expect(throws: LocusKitError.self) {
            _ = try await h.kit.getDrawers(in: h.handle, ids: [a], hydrationLevel: .structured)
        }
        let result = try await call("moot_lens_successors", ["wing": .string("xspell"), "anchor_memory_id": .string(Self.idA.uuidString)], in: h)
        #expect(isError(result), "a failed identity read keeps the lens refusal; got: \(result)")
        let error = result.objectValue?["structuredContent"]?.objectValue?["error"]?.objectValue
        #expect(error?["code"] == .string("lens_unavailable"))
        #expect(error?["message"] == .string("The requested lens operation is unavailable in the selected estate."))
        #expect(error?["retryable"] == .bool(false))
    }

    @Test func factSuccessorsGateTheReferencedCopyBeforeDeduplicating() async throws {
        let h = try await makeHarness("fact-copy-gate")
        let a = try await plantRustSpelled(Self.idA, content: "fact predecessor", in: h)
        let b = try await plantRustSpelled(Self.idB, content: "fact successor", in: h)
        let source = try await storedDrawer(a, in: h)
        try await setSourceBitmap(a, bitmap: (source.adjectiveBitmap & ~63) | Int64(State.superseded.rawValue), in: h)
        try await plantFact(sourceID: a, in: h)
        try await plantDuplicate(Self.idB, template: b, in: h)
        let upper = try await storedDrawer(Self.idB.uuidString, in: h)
        let edge = tunnel(from: Self.idB.uuidString, to: a, lifecycle: .active, kind: .supersedes)
        try await h.estate.addTunnel(edge)
        #expect(try await h.kit.getTunnel(in: h.handle, id: edge.id)?.adjectiveSensitivity.rawValue ?? 63 <= AdjectiveSensitivity.elevated.rawValue)
        // Raise the referenced drawer only after the edge is stored, so its
        // inherited sensitivity cannot mask the endpoint-copy gate.
        try await setSourceBitmap(Self.idB.uuidString, bitmap: (upper.adjectiveBitmap & ~(63 << 6))
            | (Int64(AdjectiveSensitivity.restricted.rawValue) << 6), in: h)
        let result = try await factSearch(in: h)
        let row = try #require(data(result)?["facts"]?.arrayValue?.first?.objectValue)
        #expect(row["source_superseded_by"] == .array([]),
                "a visible alternate copy cannot bypass the referenced copy's ceiling; got: \(result)")
    }

    @Test func reviewTunnelRefusesAnUnreadableEndpointWithoutWriting() async throws {
        let h = try await makeHarness("review-unreadable")
        let a = try await plantRustSpelled(Self.idA, content: "unreadable endpoint", in: h)
        let b = try await plantRustSpelled(Self.idB, content: "readable endpoint", in: h)
        let tunnelID = UUID().uuidString
        try await h.estate.addTunnel(tunnel(id: tunnelID, from: a, to: b, lifecycle: .proposed))
        let before = try #require(try await h.kit.getTunnel(in: h.handle, id: tunnelID))
        try await setDrawerValue(a, column: "lineageID", value: .text("not-a-lineage-uuid"), in: h)
        await #expect(throws: LocusKitError.self) {
            _ = try await h.kit.getDrawers(in: h.handle, ids: [a], hydrationLevel: .bitmapOnly)
        }
        let result = try await call("moot_review_tunnel", ["tunnel_id": .string(tunnelID), "decision": .string("endorse")], in: h)
        #expect(isError(result), "unreadable endpoint must refuse; got: \(result)")
        let error = result.objectValue?["structuredContent"]?.objectValue?["error"]?.objectValue
        #expect(error?["code"] == .string("mutation_unavailable"))
        #expect(error?["message"] == .string("The requested mutation is unavailable in the selected estate."))
        #expect(error?["retryable"] == .bool(false))
        #expect(try await h.kit.getTunnel(in: h.handle, id: tunnelID) == before, "refused review writes nothing")
    }

    @Test func reviewTunnelAcceptsAnInCeilingCrossSpelledEndpoint() async throws {
        let h = try await makeHarness("review-visible")
        let a = try await plantRustSpelled(Self.idA, content: "visible endpoint", in: h)
        let b = try await plantRustSpelled(Self.idB, content: "other endpoint", in: h)
        let tunnelID = UUID().uuidString
        try await h.estate.addTunnel(tunnel(id: tunnelID, from: Self.idA.uuidString, to: b, lifecycle: .proposed))
        #expect(a != Self.idA.uuidString)
        let result = try await call("moot_review_tunnel", ["tunnel_id": .string(tunnelID), "decision": .string("endorse")], in: h)
        #expect(!isError(result), "a visible cross-spelled endpoint must not be blanket-refused; got: \(result)")
    }
}
