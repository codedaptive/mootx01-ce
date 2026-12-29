// S241ProposalFilingTests+ReplayMatching.swift: the replay-label matching tests of S241ProposalFilingTests.

import Foundation
import PersistenceKit
import Testing
@testable import LocusKit

extension S241ProposalFilingTests {

    @Test(arguments: Backend.allCases)
    func legacy_stored_label_carries_the_replay_marker(_ backend: Backend) async throws {
        let pair = try await S241Fixture.pair(backend)
        let outcome = try await pair.store.fileAtomicConflictProposal(
            try S241Fixture.request(pair), now: S241Fixture.filedNow)
        let created = try #require(S241Fixture.tunnel(outcome))
        #expect(created.label == S241Fixture.stored(S241Fixture.renewalID, replay: S241Fixture.replayOne),
                "\(backend): display label, marker, lowercase hex, closing bracket")

        // A stored label equal to the bare display label carries no identity, so it is no replay.
        let plain = try await S241Fixture.pair(backend)
        try await plain.store.addTunnel(S241Fixture.edge(plain, label: S241Fixture.renewalID, raw: 3))
        let answer = try await plain.store.fileAtomicConflictProposal(
            try S241Fixture.request(plain), now: S241Fixture.filedNow)
        #expect(S241Fixture.describe(answer) == "created", "\(backend): a bare display label is not a replay")
    }

    @Test(arguments: Backend.allCases)
    func legacy_token_must_be_the_complete_final_token(_ backend: Backend) async throws {
        let renewal = S241Fixture.renewalID
        let cases: [(name: String, label: String, expected: String)] = [
            ("complete legacy token, same identity", renewal + " " + S241Fixture.replayOne, "settled"),
            ("token glued to the renewal", renewal + S241Fixture.replayOne, "created"),
            ("token with a prefix character", renewal + " x" + S241Fixture.replayOne, "created"),
            ("complete legacy token, other identity", renewal + " " + S241Fixture.replayTwo, "created"),
            ("bare replay identity, no display label or separator", S241Fixture.replayOne, "created"),
        ]
        for c in cases {
            let pair = try await S241Fixture.pair(backend)
            try await pair.store.addTunnel(S241Fixture.edge(pair, label: c.label, raw: 3))
            let answer = try await pair.store.fileAtomicConflictProposal(
                try S241Fixture.request(pair), now: S241Fixture.filedNow)
            #expect(S241Fixture.describe(answer) == c.expected, "\(backend) \(c.name)")
        }
    }

    @Test(arguments: Backend.allCases)
    func legacy_suffix_replay_is_not_an_exact_match(_ backend: Backend) async throws {
        let renewal = S241Fixture.renewalID
        let variants: [(name: String, identity: String)] = [
            ("identity extended", S241Fixture.replayOne + "x"),
            ("identity truncated", String(S241Fixture.replayOne.dropLast())),
            ("identity prefixed", "zz" + S241Fixture.replayOne),
        ]
        for v in variants {
            let pair = try await S241Fixture.pair(backend)
            try await pair.store.addTunnel(S241Fixture.edge(
                pair, label: S241Fixture.stored(renewal, replay: v.identity), raw: 3))
            let answer = try await pair.store.fileAtomicConflictProposal(
                try S241Fixture.request(pair), now: S241Fixture.filedNow)
            #expect(S241Fixture.describe(answer) == "created", "\(backend) \(v.name): not an exact replay")
        }
    }

    /// R@1 and R@10 share a prefix. A withdrawn R@10 must not settle an R@1 filing.
    @Test(arguments: Backend.allCases)
    func legacy_r10_stored_does_not_settle_r1(_ backend: Backend) async throws {
        let pair = try await S241Fixture.pair(backend)
        try await pair.store.addTunnel(S241Fixture.edge(
            pair, label: S241Fixture.stored("tier2:negation_asymmetry@10", replay: S241Fixture.replayTwo), raw: 3))
        let answer = try await pair.store.fileAtomicConflictProposal(
            try S241Fixture.request(pair), now: S241Fixture.filedNow)
        #expect(S241Fixture.describe(answer) == "created", "\(backend): R@1 files past a withdrawn R@10")
    }

    /// A tombstoned exact replay settles with no write, whatever its lifecycle and whatever
    /// other live edge the pair holds.
    @Test(arguments: Backend.allCases)
    func legacy_tombstoned_exact_replay_is_settled(_ backend: Backend) async throws {
        for raw in [0, 1, 3] {
            let pair = try await S241Fixture.pair(backend)
            try await pair.store.addTunnel(S241Fixture.edge(
                pair, id: "tombstoned-replay", label: S241Fixture.stored(S241Fixture.renewalID, replay: S241Fixture.replayOne),
                raw: raw, tombstonedAt: S241Fixture.tombstone))
            try await pair.store.addTunnel(S241Fixture.edge(pair, id: "other-live", label: "unrelated live edge", raw: 0))
            let before = try await S241Fixture.contradicts(pair.store).count
            let answer = try await pair.store.fileAtomicConflictProposal(
                try S241Fixture.request(pair), now: S241Fixture.filedNow)
            #expect(S241Fixture.describe(answer) == "settled", "\(backend) raw \(raw): a tombstoned exact replay settles")
            #expect(try await S241Fixture.contradicts(pair.store).count == before,
                    "\(backend) raw \(raw): a tombstoned exact replay writes nothing")
        }
    }

    @Test(arguments: Backend.allCases)
    func legacy_tombstoned_live_fallback_is_not_existing(_ backend: Backend) async throws {
        let pair = try await S241Fixture.pair(backend)
        try await pair.store.addTunnel(S241Fixture.edge(
            pair, label: S241Fixture.stored(S241Fixture.renewalID, replay: S241Fixture.replayTwo), raw: 1,
            tombstonedAt: S241Fixture.tombstone))
        let answer = try await pair.store.fileAtomicConflictProposal(
            try S241Fixture.request(pair), now: S241Fixture.filedNow)
        #expect(S241Fixture.describe(answer) == "created",
                "\(backend): a tombstoned proposed edge is not a live edge, so the pair files")
        #expect(try await S241Fixture.contradicts(pair.store).count == 2, "\(backend): the new edge is written")
    }

    /// Between two live edges, the exact replay answers existing with its own edge.
    @Test(arguments: Backend.allCases)
    func exact_live_replay_wins_over_other_live_edge(_ backend: Backend) async throws {
        let pair = try await S241Fixture.pair(backend)
        try await pair.store.addTunnel(S241Fixture.edge(pair, id: "other-live", label: "other live edge", raw: 0))
        try await pair.store.addTunnel(S241Fixture.edge(
            pair, id: "exact-replay", label: S241Fixture.stored(S241Fixture.renewalID, replay: S241Fixture.replayOne), raw: 1))
        let answer = try await pair.store.fileAtomicConflictProposal(
            try S241Fixture.request(pair), now: S241Fixture.filedNow)
        #expect(S241Fixture.tunnel(answer)?.id == "exact-replay", "\(backend): the exact replay answers, not the other live edge")
        #expect(S241Fixture.describe(answer) == "existing", "\(backend): an exact live replay is existing")
    }
}
