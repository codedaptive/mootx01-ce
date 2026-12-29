// DreamAssociatesDispatchTests.swift
//
// ARIA dispatch tests for the `associates` argument on `moot_dream` (step 3.5).
//
// Tests drive the real dispatcher with a GLK estate wired identically to
// ContradictionHunterEndToEndTests: one storage, a token-bag embedding provider,
// the current GLK layout + wireGLKSubstores so the VectorStore is live.
//
// Coverage:
//   1. associates=all on an estate with similar planted rows → structured data
//      field `associationsWritten: N` appears in structuredContent.data with N>0.
//   2. associates=off → the step is entirely skipped; `associationsWritten`
//      is absent from structuredContent.data.
//   3. associates=all with 2 items → `associationsNonUniqueProbes` is present
//      (count of (probe, lane) scans whose whole ladder pool was one tie group;
//      incremented once per lane, so it can exceed `probed` and is not bounded
//      by allModeMaxProbe, which caps the probe set only).
//   4. allModeMaxProbe constant is 10_000 (compile-time pin).
//   5. associates=all probes more items than the default 50-probe cadence when
//      the estate has older items beyond the default probe window.
//   6. associates=<unknown> is refused with JSON-RPC -32602; no write runs.
//   7. associates=OFF (uppercase) is accepted and behaves as "off".
//   8. absent associates and associates=recent probe the same window (Gate A).
//   9. associates=RECENT (uppercase) is accepted and behaves as "recent".
//  10. a second identical associates=all pass writes no duplicate association.
//
// This file holds Tests 1, 2 and 10; +ProbeBounds holds 3 to 5, +ModeValues 6, 7
// and 9, +AbsentAndRecent 8, and +Support the estate wiring.

import Testing
import Foundation
import GeniusLocusKit
import GeniusLocusKitSchemaMigrations
import LocusKit
import CorpusKit
import SynapseKit
import PersistenceKit
import PersistenceKitInMemory
import ServingLib
@testable import AriaMCP

@Suite("Dream associates dispatch — step 3.5 ARIA surface")
struct DreamAssociatesDispatchTests {

    // MARK: - Test 1 — associates=all writes associations for similar rows

    /// When `associates=all` is passed, `moot_dream` runs step 3.5 over all items
    /// in the VectorStore. Planting highly similar sentences produces proximity
    /// pairs with small Hamming distance; at least one pair is written.
    ///
    /// The response must contain the `associationsWritten:` line with N>0.
    @Test
    func dreamAssociatesAllWritesOnSimilarPair() async throws {
        let (dispatcher, kit, handle) = try await makeDispatcher()
        defer { Task { try? await kit.close(handle) } }

        // Plant three sentences sharing most tokens — high token-bag overlap
        // guarantees small SimHash Hamming distance.
        try await file("the api timeout is thirty seconds on all endpoints", via: dispatcher)
        try await file("the api timeout is ninety seconds on all endpoints", via: dispatcher)
        try await file("the api timeout is sixty seconds on all endpoints", via: dispatcher)

        // Run moot_dream with associates=all (full-estate coverage).
        let result = try await dispatcher.dispatch(
            name: "moot_dream",
            arguments: .object([
                "now": .string("2026-06-11T00:00:00Z"),
                "associates": .string("all"),
            ]))

        guard case let .object(obj) = result,
              let isErrorVal = obj["isError"],
              case let .bool(isError) = isErrorVal, !isError
        else {
            Issue.record("Unexpected result shape or error: \(result)")
            return
        }

        // v2 puts structured fields in structuredContent.data, not the text body.
        let data = try #require(
            obj["structuredContent"]?.objectValue?["data"]?.objectValue,
            "structuredContent.data must be present in a successful v2 response")

        // associationsWritten must be present and > 0 — at least one proximity
        // pair was found among the planted similar sentences.
        let written = try #require(data["associationsWritten"]?.integerValue,
                                   "associates=all must produce associationsWritten in data")
        #expect(written > 0,
                "associationsWritten must be > 0 for high-overlap pairs; got \(written)")
    }

    // MARK: - Test 10 — a second all-mode pass writes no duplicate association

    /// A second identical all-mode pass may inspect the same estate, but it
    /// must not persist a duplicate association for a pair already settled by
    /// the first pass.
    @Test
    func dreamAssociatesAllSecondPassWritesNoDuplicateAssociations() async throws {
        let (dispatcher, kit, handle) = try await makeDispatcher()
        defer { Task { try? await kit.close(handle) } }
        for content in [
            "idempotent dream association alpha signal",
            "idempotent dream association beta signal",
            "idempotent dream association gamma signal",
        ] {
            try await file(content, via: dispatcher)
        }
        let arguments: JSONValue = .object([
            "now": .string("2026-09-01T00:00:00Z"),
            "associates": .string("all"),
        ])
        let first = try await dispatcher.dispatch(name: "moot_dream", arguments: arguments)
        let firstData = try #require(first.objectValue?["structuredContent"]?.objectValue?["data"]?.objectValue)
        let firstWritten = try #require(firstData["associationsWritten"]?.integerValue)
        #expect(firstWritten > 0, "the first pass must settle a real association")

        let second = try await dispatcher.dispatch(name: "moot_dream", arguments: arguments)
        let secondData = try #require(second.objectValue?["structuredContent"]?.objectValue?["data"]?.objectValue)
        #expect(secondData["associationsWritten"]?.integerValue == 0,
                "an unchanged second pass must not write duplicate associations")
    }

    // MARK: - Test 2 — associates=off skips the step entirely

    /// When `associates=off` is passed, step 3.5 is entirely bypassed — the
    /// `assocLine` variable is never set so `associationsWritten:` does NOT appear
    /// in the response body regardless of estate content.
    @Test
    func dreamAssociatesOffSkipsStep() async throws {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "dream-assoc-off-test")
        let storage = InMemoryStorage(
            configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: Date(timeIntervalSince1970: 1_700_000_000))
        let handle = try await kit.open(
            storage: storage, owner: owner,
            identityKeyStore: InMemoryEstateIdentityKeyStore(), now: Date(timeIntervalSince1970: 1_700_000_000))
        let dispatcher = ToolDispatcher(kit: kit, handle: handle)

        // Run moot_dream with associates=off on a bare estate.
        let result = try await dispatcher.dispatch(
            name: "moot_dream",
            arguments: .object([
                "now": .string("2026-06-11T00:00:00Z"),
                "associates": .string("off"),
            ]))

        guard case let .object(obj) = result,
              let isErrorVal = obj["isError"],
              case let .bool(isError) = isErrorVal, !isError
        else {
            Issue.record("Unexpected result shape or error: \(result)")
            return
        }

        // v2 puts structured fields in structuredContent.data; associates=off
        // means the sweep was skipped so associationsWritten must be absent.
        let data = try #require(
            obj["structuredContent"]?.objectValue?["data"]?.objectValue,
            "structuredContent.data must be present in a successful v2 response")
        #expect(
            data["associationsWritten"] == nil,
            "associates=off must not produce associationsWritten in data")
    }
}
