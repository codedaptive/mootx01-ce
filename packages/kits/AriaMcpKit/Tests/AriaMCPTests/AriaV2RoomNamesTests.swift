// AriaV2RoomNamesTests.swift
//
// The parent node ids the v2 lenses hand to GeniusLocusKit.resolveNodeNames:
// nil and empty ids are dropped, duplicates removed, the rest sorted, and the
// resolver is not called when no id is left. Vectors S1 to S4 of request
// neuron-reduction-room.

import Testing
@testable import AriaMCP

/// Records the id list of each resolver call. An actor, so the recorder is
/// Sendable under Swift 6 strict concurrency.
private actor RoomNameResolverCalls {
    private(set) var invocations: [[String]] = []

    func record(_ ids: [String]) {
        invocations.append(ids)
    }
}

/// The error the S4 resolver throws. Equatable, so the test can compare it.
private struct RoomNameResolverFailure: Error, Equatable {
    let reason: String
}

@Suite("AriaV2RoomNames: parent node id cleaning and resolver call")
struct AriaV2RoomNamesTests {

    /// The resolver answer used by S2 and S3: two known nodes.
    private func cannedNames() -> AriaV2RoomNames.NodeNames {
        [
            "n1": (wing: "W1", room: "R1"),
            "n2": (wing: "W2", room: "R2"),
        ]
    }

    /// S1: parentNodeIDs drops nil and empty ids, removes duplicates, sorts.
    @Test("S1 parentNodeIDs drops nil and empty ids, removes duplicates, sorts ascending")
    func parentNodeIDsCleansAndSorts() {
        #expect(AriaV2RoomNames.parentNodeIDs([nil, "", "b", "a", "b"]) == ["a", "b"])
    }

    /// S2: with no non-empty id, the resolver is not called and the map is empty.
    @Test("S2 resolve with no non-empty id does not call the resolver and returns an empty map")
    func noIDsSkipsResolver() async throws {
        let calls = RoomNameResolverCalls()
        let canned = cannedNames()
        let names = try await AriaV2RoomNames.resolve([nil, ""]) { ids in
            await calls.record(ids)
            return canned
        }
        let invocations = await calls.invocations
        #expect(invocations.isEmpty, "resolver was called with \(invocations)")
        #expect(names.isEmpty, "resolve returned \(names.count) entries")
    }

    /// S3: the resolver is called once with the cleaned ids; its map comes back unchanged.
    @Test("S3 resolve calls the resolver once with the cleaned ids and returns its map unchanged")
    func resolverGetsCleanedIDs() async throws {
        let calls = RoomNameResolverCalls()
        let canned = cannedNames()
        let names = try await AriaV2RoomNames.resolve(["n2", "", "n1", "n2"]) { ids in
            await calls.record(ids)
            return canned
        }
        let invocations = await calls.invocations
        #expect(invocations == [["n1", "n2"]], "resolver calls were \(invocations)")
        let rooms = names.mapValues { $0.room }
        #expect(rooms == ["n1": "R1", "n2": "R2"], "rooms were \(rooms)")
    }

    // Rust twin: `resolver_error_propagates` in rust/src/v2/room_names/room_names_tests.rs; `fill_match_rooms_with` returns the
    // resolver's error unchanged, as `resolve` throws it.
    /// S4: a resolver error invoked with a non-empty list propagates out of resolve.
    /// Passes against the stub as well: the stub also forwards the call and rethrows.
    @Test("S4 a resolver error propagates out of resolve unchanged")
    func resolverErrorPropagates() async throws {
        let calls = RoomNameResolverCalls()
        let failure = RoomNameResolverFailure(reason: "estate unavailable")
        do {
            _ = try await AriaV2RoomNames.resolve(["n1", nil]) { ids in
                await calls.record(ids)
                throw failure
            }
            Issue.record("resolve returned normally; the resolver's error was swallowed")
        } catch let error as RoomNameResolverFailure {
            #expect(error == failure)
        }
        let invocations = await calls.invocations
        #expect(invocations == [["n1"]], "resolver calls were \(invocations)")
    }
}
