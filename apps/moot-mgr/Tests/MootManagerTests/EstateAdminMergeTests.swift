// EstateAdminMergeTests.swift
//
// Test file over 150 lines: one suite, kept whole (small-files rule 4 allows tests to 300).
//
// Vector tests for the multi-estate merge on GET /api/estates.
//
// `EstateAdminPayload.merged(local:daemon:)` combines the section the resident
// host provisions (local) with the ARIA_MCP resident daemon section proxied by
// moot-mgr (daemon). A daemon row may carry a `dutyState` for its EstateHost;
// older daemons may omit it. Local-only rows have no `dutyState`, so the field
// is optional and an absent key decodes to nil.
//
// Pure value tests: no store, no estate, no network. The Rust port carries the
// same vector names so the two ports can be compared one-to-one.
//
// Vector labels (V1 to V8) name the merge rule's cases:
//   V1 union, V2 case-insensitive collision, V3 daemon down, V4 daemon row without
//   dutyState, V5 output order, V6 nil/empty edges, V7 Codable round trip,
//   V8 duplicate daemon UUIDs: first match wins, unmatched duplicates append.

import Testing
import Foundation
@testable import MootManager

// MARK: - Fixtures

// Four fixed UUIDs. `u1` is `U1` lowercased: the same estate spelled in two
// cases, which is the collision the merge must resolve (V2, V4, V5).
private let U1 = "AAAAAAAA-0000-0000-0000-000000000001"
private let U2 = "AAAAAAAA-0000-0000-0000-000000000002"
private let U3 = "AAAAAAAA-0000-0000-0000-000000000003"
private let U4 = "AAAAAAAA-0000-0000-0000-000000000004"
private let u1 = U1.lowercased()

/// An entry with kind "GLK". Backend and mount state default to the values most
/// local rows carry; `duty` defaults to nil, the value of a local-only row.
private func e(
    _ uuid: String,
    _ name: String,
    backend: String = "SQLite",
    mount: String = "mounted",
    duty: String? = nil
) -> EstateAdminEntry {
    EstateAdminEntry(
        estateUUID: uuid,
        estateName: name,
        kind: "GLK",
        backend: backend,
        mountState: mount,
        dutyState: duty
    )
}

/// Parse encoded bytes as a top-level JSON object. Used to check which keys are
/// present on the wire, which a decode-and-compare round trip cannot show.
private func jsonObject(_ data: Data) throws -> [String: Any] {
    let object = try JSONSerialization.jsonObject(with: data)
    return try #require(object as? [String: Any])
}

@Suite("EstateAdmin — multi-estate merge")
struct EstateAdminMergeTests {

    // MARK: - Merge vectors

    @Test("V1 union: local-only then daemon-only rows, both kept, local dutyState nil")
    func unionKeepsLocalThenDaemonRows() throws {
        let local = EstateAdminPayload(hosted: [e(U1, "l1"), e(U2, "l2")])
        let daemon = EstateAdminPayload(hosted: [e(U3, "d3", duty: "running")])

        let merged = try #require(EstateAdminPayload.merged(local: local, daemon: daemon))

        #expect(merged.hosted.map { $0.estateName } == ["l1", "l2", "d3"])
        #expect(merged.hosted == [e(U1, "l1"), e(U2, "l2"), e(U3, "d3", duty: "running")])
        // Local rows never carry a dutyState, so both stay nil.
        #expect(merged.hosted[0].dutyState == nil)
        #expect(merged.hosted[1].dutyState == nil)
        #expect(merged.hosted[2].dutyState == "running")
    }

    @Test("V2 collision: UUIDs match case-insensitively and the whole daemon row replaces the local row")
    func collisionIsCaseInsensitiveAndDaemonRowWins() throws {
        // Local spells the UUID in uppercase; the daemon spells it in lowercase
        // and reports different backend, mount state and name. The daemon row
        // must win in every field, including the lowercase UUID text.
        let local = EstateAdminPayload(hosted: [e(U1, "local", backend: "SQLite", mount: "mounted")])
        let daemon = EstateAdminPayload(hosted: [
            e(u1, "daemon", backend: "PostgreSQL", mount: "quiesced", duty: "running"),
        ])

        let merged = try #require(EstateAdminPayload.merged(local: local, daemon: daemon))

        // Exactly one row: the daemon row.
        #expect(merged.hosted == [e(u1, "daemon", backend: "PostgreSQL", mount: "quiesced", duty: "running")])
        #expect(merged.hosted.first?.estateUUID == u1)
        #expect(merged.hosted.first?.dutyState == "running")
    }

    @Test("V3 daemon down: a nil daemon section returns the local section unchanged")
    func daemonDownReturnsLocalUnchanged() {
        let local = EstateAdminPayload(hosted: [e(U1, "l1"), e(U2, "l2")])

        let merged = EstateAdminPayload.merged(local: local, daemon: nil)

        #expect(merged == local)
    }

    @Test("V4 daemon row without dutyState decodes with nil and replaces the local row whole")
    func daemonRowWithoutDutyStateDecodesAsNil() throws {
        // The wire form has no dutyState key at all. An older daemon omits it,
        // and the decode must still succeed with the field nil.
        let wire = """
        {"hosted":[{"estateUUID":"\(u1)","estateName":"d","kind":"GLK","backend":"SQLite","mountState":"mounted"}]}
        """
        let daemon = try JSONDecoder().decode(EstateAdminPayload.self, from: Data(wire.utf8))
        #expect(daemon.hosted.first?.dutyState == nil)

        let local = EstateAdminPayload(hosted: [e(U1, "local")])
        let merged = try #require(EstateAdminPayload.merged(local: local, daemon: daemon))

        // The daemon row replaces the local row: its name is "d", not "local".
        // The merged payload equals the daemon payload exactly.
        #expect(merged == daemon)
        #expect(merged.hosted.count == 1)
        #expect(merged.hosted.first?.estateUUID == u1)
        #expect(merged.hosted.first?.estateName == "d")
        #expect(merged.hosted.first?.dutyState == nil)
    }

    @Test("V5 order: local order first with matched rows replaced in place, then unmatched daemon rows in daemon order")
    func orderIsLocalOrderThenUnmatchedDaemonOrder() throws {
        let local = EstateAdminPayload(hosted: [e(U2, "l2"), e(U1, "l1")])
        let daemon = EstateAdminPayload(hosted: [
            e(U4, "d4"),
            e(u1, "d1", duty: "stopped"),
            e(U3, "d3"),
        ])

        let merged = try #require(EstateAdminPayload.merged(local: local, daemon: daemon))

        // U2 keeps the local row and its position. U1 (local second) is replaced
        // in place by the daemon row for u1. U4 and U3 follow in daemon order. The
        // daemon row for u1 is not repeated at the end.
        #expect(merged.hosted == [
            e(U2, "l2"),
            e(u1, "d1", duty: "stopped"),
            e(U4, "d4"),
            e(U3, "d3"),
        ])
    }

    @Test("V6 edges: (nil, nil) is nil; (nil, daemon) is the daemon section; (empty local, nil) is an empty section, not nil")
    func mergeEdgesPreserveNilAndEmpty() {
        // Both sides absent: no section at all.
        #expect(EstateAdminPayload.merged(local: nil, daemon: nil) == nil)

        // Only the daemon reports: its section comes through unchanged.
        let daemonOnly = EstateAdminPayload(hosted: [e(U3, "d3", duty: "running")])
        #expect(EstateAdminPayload.merged(local: nil, daemon: daemonOnly) == daemonOnly)

        // An empty local section is still a section. The result is a present
        // payload with no rows, which is a different answer from nil (no section).
        let emptyLocal = EstateAdminPayload(hosted: [])
        #expect(EstateAdminPayload.merged(local: emptyLocal, daemon: nil) == emptyLocal)
    }

    @Test("V8 duplicate daemon UUIDs: first match wins; unmatched duplicates retain daemon order")
    func v8_duplicate_daemon_uuids_first_match_wins_and_unmatched_duplicates_append() throws {
        let daemon = EstateAdminPayload(hosted: [e(U1, "a"), e(u1, "b")])
        let local = EstateAdminPayload(hosted: [e(U1, "l")])
        let matched = try #require(EstateAdminPayload.merged(local: local, daemon: daemon))
        #expect(matched.hosted == [e(U1, "a")])

        let emptyLocal = EstateAdminPayload(hosted: [])
        let unmatched = try #require(EstateAdminPayload.merged(local: emptyLocal, daemon: daemon))
        #expect(unmatched.hosted == [e(U1, "a"), e(u1, "b")])
    }

    // MARK: - Codable vectors

    @Test("V7 round trip: dutyState running is encoded as a key and decodes back equal")
    func roundTripCarriesDutyState() throws {
        let original = e(U1, "run", duty: "running")

        let data = try JSONEncoder().encode(original)

        // Check the wire key and its value directly. A round trip alone would not
        // catch a renamed key: both encode and decode would use the same new name.
        let object = try jsonObject(data)
        #expect((object["dutyState"] as? String) == "running")

        let decoded = try JSONDecoder().decode(EstateAdminEntry.self, from: data)
        #expect(decoded == original)
    }

    @Test("V7 omission: a nil dutyState is left out of the encoded object, not written as null")
    func nilDutyStateOmitsKey() throws {
        let data = try JSONEncoder().encode(e(U1, "idle"))

        // `keys.contains` rather than a subscript lookup: a JSON null would make
        // the subscript non-nil (NSNull), so the subscript cannot tell null from absent.
        let object = try jsonObject(data)
        #expect(!object.keys.contains("dutyState"))
    }
}
