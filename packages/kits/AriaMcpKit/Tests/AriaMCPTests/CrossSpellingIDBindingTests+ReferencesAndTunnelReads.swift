// CrossSpellingIDBindingTests+ReferencesAndTunnelReads.swift: written references carry the stored spelling, and tunnel reads follow every spelling.

import Testing
import Foundation
import GeniusLocusKit
@testable import LocusKit // @testable: Estate.store, DrawerStore.addDrawer and Estate.addTunnel are internal
import PersistenceKit
import PersistenceKitInMemory
@testable import AriaMCP

extension CrossSpellingIDBindingTests {

    // MARK: - References carry the stored spelling

    @Test func linkMemoriesWritesTheStoredSpellingOfBothEndpoints() async throws {
        let h = try await makeHarness("link")
        let a = try await plantRustSpelled(Self.idA, content: "xspell link source", in: h)
        let b = try await plantRustSpelled(Self.idB, content: "xspell link target", in: h)

        let result = try await call("moot_link_memories", [
            "from_id": .string(Self.idA.uuidString),
            "to_id": .string(Self.idB.uuidString),
            "relationship": .string("relates"),
        ], in: h)

        #expect(!isError(result), "link must find both lowercase-stored drawers; got: \(result)")
        let tunnels = try await h.kit.allTunnels(in: h.handle)
        let written = try #require(tunnels.first(where: { $0.label == "relates" }), "the link writes one tunnel")
        #expect(written.sourceDrawerId == a, "source endpoint must be the stored spelling exactly; got: \(String(describing: written.sourceDrawerId))")
        #expect(written.targetDrawerId == b, "target endpoint must be the stored spelling exactly; got: \(String(describing: written.targetDrawerId))")
    }

    @Test func fileFactRecordsTheSourceInItsStoredSpelling() async throws {
        let h = try await makeHarness("filefact")
        let stored = try await plantRustSpelled(Self.idA, content: "xspell fact source", in: h)

        let result = try await call("moot_file_fact", [
            "subject": .string("xspell subject"),
            "predicate": .string("cites"),
            "object": .string("a lowercase source"),
            "source_memory_id": .string(Self.idA.uuidString),
        ], in: h)

        #expect(!isError(result), "file_fact must admit the lowercase-stored source; got: \(result)")
        #expect(data(result)?["source_memory_id"] == nil, "the filing reply must not echo the source ID")
        let facts = try await h.kit.kgFacts(in: h.handle, subjectEq: "xspell subject")
        let fact = try #require(facts.first, "the fact must be stored")
        #expect(fact.sourceDrawerID == stored,
                "the stored fact must carry the source's stored spelling exactly; got: \(fact.sourceDrawerID)")
    }

    // MARK: - Tunnel reads follow every spelling

    @Test func connectionSearchFindsEdgesStoredInTheOtherPortsSpelling() async throws {
        let h = try await makeHarness("csearch")
        let a = try await plantRustSpelled(Self.idA, content: "xspell search source", in: h)
        let b = try await plantRustSpelled(Self.idB, content: "xspell search target", in: h)
        try await h.estate.addTunnel(tunnel(from: a, to: b, lifecycle: .active))

        let result = try await call("moot_connection_search", [
            "memory_id": .string(Self.idA.uuidString),
            "direction": .string("outgoing"),
        ], in: h)

        #expect(!isError(result), "connection_search must answer; got: \(result)")
        #expect(text(result) == "Found 1 authorized connections.",
                "the lowercase-endpoint edge must be found; got: \(text(result))")
    }

    @Test func connectionMapFollowsEdgesStoredInTheOtherPortsSpelling() async throws {
        let h = try await makeHarness("cmap")
        let a = try await plantRustSpelled(Self.idA, content: "xspell map A", in: h)
        let b = try await plantRustSpelled(Self.idB, content: "xspell map B", in: h)
        let c = try await plantRustSpelled(Self.idC, content: "xspell map C", in: h)
        try await h.estate.addTunnel(tunnel(from: a, to: b, lifecycle: .active))
        try await h.estate.addTunnel(tunnel(from: b, to: c, lifecycle: .active))

        let result = try await call("moot_connection_map", [
            "memory_id": .string(Self.idA.uuidString),
            "depth": .integer(2),
        ], in: h)

        #expect(!isError(result), "connection_map must answer; got: \(result)")
        #expect(text(result) == "Mapped 2 authorized connections.",
                "the second hop B->C must be followed through B's stored spelling; got: \(text(result))")
    }

    @Test func memoryGetFullReturnsTunnelsStoredInTheOtherPortsSpelling() async throws {
        let h = try await makeHarness("mget")
        let a = try await plantRustSpelled(Self.idA, content: "xspell get near", in: h)
        let b = try await plantRustSpelled(Self.idB, content: "xspell get far", in: h)
        // A mixed estate: both drawers are stored lowercase, the tunnel names
        // them in the uppercase spelling.
        let upperA = Self.idA.uuidString, upperB = Self.idB.uuidString
        #expect(upperA != a && upperB != b, "the endpoint text must be spelled unlike its stored drawer")
        try await h.estate.addTunnel(tunnel(from: upperA, to: upperB, lifecycle: .active))

        let result = try await call("moot_memory_get", [
            "memory_id": .string(Self.idA.uuidString),
            "depth": .string("full"),
        ], in: h)

        #expect(!isError(result), "memory_get must find the lowercase-stored drawer; got: \(result)")
        let memory = data(result)?["memories"]?.arrayValue?.first?.objectValue
        let tunnels = memory?["tunnels"]?.arrayValue ?? []
        #expect(tunnels.count == 1, "the uppercase-endpoint tunnel must be listed; got: \(String(describing: memory))")
        #expect(tunnels.first?.objectValue?["far_endpoint_id"]?.stringValue == b,
                "far endpoint prints canonical lowercase")
    }

    @Test func connectionSearchShowsAnEdgeWhoseEndpointIsSpelledUnlikeItsMemory() async throws {
        let h = try await makeHarness("csearch-mixed")
        let a = try await plantRustSpelled(Self.idA, content: "xspell mixed search source", in: h)
        let b = try await plantRustSpelled(Self.idB, content: "xspell mixed search target", in: h)
        // A mixed estate: both drawers are stored lowercase, the tunnel names
        // them in the uppercase spelling.
        let upperA = Self.idA.uuidString, upperB = Self.idB.uuidString
        #expect(upperA != a && upperB != b, "the endpoint text must be spelled unlike its stored drawer")
        try await h.estate.addTunnel(tunnel(from: upperA, to: upperB, lifecycle: .active))

        let result = try await call("moot_connection_search", [
            "memory_id": .string(Self.idA.uuidString),
            "direction": .string("outgoing"),
        ], in: h)

        #expect(!isError(result), "connection_search must answer; got: \(result)")
        #expect(text(result) == "Found 1 authorized connections.",
                "the edge whose endpoints are spelled unlike their memories must be shown; got: \(text(result))")
    }
}
