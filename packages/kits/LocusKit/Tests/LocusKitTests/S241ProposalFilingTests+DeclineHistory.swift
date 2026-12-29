// S241ProposalFilingTests+DeclineHistory.swift: the decline-policy and decline-history tests of S241ProposalFilingTests.

import Foundation
import PersistenceKit
import Testing
@testable import LocusKit

extension S241ProposalFilingTests {

    @Test(arguments: Backend.allCases)
    func legacy_unknown_tier_history_reaches_the_policy(_ backend: Backend) async throws {
        let pair = try await S241Fixture.pair(backend)
        for seed in [("note with no tier", 3), ("dcp: earlier declined", 3),
                     ("tier2: earlier declined", 2), ("tier3: earlier declined", 3)] {
            try await pair.store.addTunnel(S241Fixture.edge(pair, label: seed.0, raw: seed.1))
        }
        let recorder = S241Fixture.PolicyRecorder()
        let answer = try await pair.store.fileAtomicConflictProposal(
            try S241Fixture.request(pair, decline: recorder.policy(suppress: false)), now: S241Fixture.filedNow)
        #expect(S241Fixture.describe(answer) == "created", "\(backend): the policy allows the filing")

        let calls = recorder.calls
        #expect(calls.count == 1, "\(backend): the policy is consulted once")
        let history = calls.first?.history ?? []
        #expect(history.count == 4, "\(backend): every withdrawn row reaches the policy")
        #expect(history.contains { $0.label == "note with no tier" && $0.tier == nil },
                "\(backend): an unprefixed label is passed with no tier")
        #expect(history.contains { $0.label == "dcp: earlier declined" && $0.tier == 1 }, "\(backend): dcp: is tier 1")
        #expect(history.contains { $0.label == "tier2: earlier declined" && $0.tier == 2 }, "\(backend): tier2: is tier 2")
        #expect(history.contains { $0.label == "tier3: earlier declined" && $0.tier == 3 }, "\(backend): tier3: is tier 3")
    }

    /// The policy receives the request's tier and renewal identity, and each history label
    /// in full, replay marker included.
    @Test(arguments: Backend.allCases)
    func policy_receives_request_tier_and_renewal_identity(_ backend: Backend) async throws {
        let pair = try await S241Fixture.pair(backend)
        let withdrawn = S241Fixture.stored(S241Fixture.renewalID, replay: S241Fixture.replayTwo)
        try await pair.store.addTunnel(S241Fixture.edge(pair, label: withdrawn, raw: 3))
        let recorder = S241Fixture.PolicyRecorder()
        _ = try await pair.store.fileAtomicConflictProposal(
            try S241Fixture.request(pair, decline: recorder.policy(suppress: false)), now: S241Fixture.filedNow)
        let call = try #require(recorder.calls.first)
        #expect(call.tier == 2, "\(backend): the request's tier reaches the policy")
        #expect(call.renewal == S241Fixture.renewalID, "\(backend): the renewal identity reaches the policy")
        #expect(call.history.contains { $0.label == withdrawn && $0.tier == 2 },
                "\(backend): the full stored label, marker included, reaches the policy")
    }

    /// Decline history is the same pair in either direction and in any endpoint case.
    @Test(arguments: Backend.allCases)
    func legacy_canonical_endpoint_case_finds_the_edge(_ backend: Backend) async throws {
        let pair = try await S241Fixture.pair(backend)
        let label = "tier3: reversed and upper-case endpoints"
        try await pair.store.addTunnel(S241Fixture.edge(
            pair, label: label, raw: 3,
            sourceId: pair.target.id.uppercased(), targetId: pair.source.id.uppercased()))
        let recorder = S241Fixture.PolicyRecorder()
        let answer = try await pair.store.fileAtomicConflictProposal(
            try S241Fixture.request(pair, decline: recorder.policy(suppress: true)), now: S241Fixture.filedNow)
        #expect(S241Fixture.describe(answer) == "settled", "\(backend): the reversed withdrawn edge is decline history")
        #expect(recorder.calls.first?.history.contains { $0.label == label && $0.tier == 3 } == true,
                "\(backend): the policy receives the reversed edge with its tier")
    }

    /// Decline history is ordered by filedAt ascending, then by the id's UTF-8 bytes. The
    /// rows are inserted out of that order, so storage order cannot satisfy the test.
    @Test(arguments: Backend.allCases)
    func history_order_is_filed_at_then_id_bytes(_ backend: Backend) async throws {
        let pair = try await S241Fixture.pair(backend)
        let t1 = S241Fixture.base.addingTimeInterval(1)
        let t5 = S241Fixture.base.addingTimeInterval(5)
        try await pair.store.addTunnel(S241Fixture.edge(pair, id: "b-row", label: "b-label", raw: 3, filedAt: t5))
        try await pair.store.addTunnel(S241Fixture.edge(pair, id: "a-row", label: "a-label", raw: 3, filedAt: t5))
        try await pair.store.addTunnel(S241Fixture.edge(pair, id: "z-row", label: "z-label", raw: 3, filedAt: t1))
        let recorder = S241Fixture.PolicyRecorder()
        _ = try await pair.store.fileAtomicConflictProposal(
            try S241Fixture.request(pair, decline: recorder.policy(suppress: false)), now: S241Fixture.filedNow)
        #expect(recorder.calls.first?.history.map { $0.label } == ["z-label", "a-label", "b-label"],
                "\(backend): filedAt ascending, then id bytes ascending")
    }

    /// Live rows never enter decline history, while tombstoned withdrawn and undeclared-raw
    /// rows do. A tombstoned proposed row is not live, so it is history only if withdrawn.
    @Test(arguments: Backend.allCases)
    func history_excludes_live_rows_and_keeps_tombstoned_declines(_ backend: Backend) async throws {
        let pair = try await S241Fixture.pair(backend)
        try await pair.store.addTunnel(S241Fixture.edge(
            pair, label: "tombstoned live", raw: 1, tombstonedAt: S241Fixture.tombstone))
        try await pair.store.addTunnel(S241Fixture.edge(pair, label: "withdrawn row", raw: 3))
        try await pair.store.addTunnel(S241Fixture.edge(
            pair, label: "tombstoned withdrawn", raw: 3, tombstonedAt: S241Fixture.tombstone))
        try await pair.store.addTunnel(S241Fixture.edge(pair, label: "undeclared raw five", raw: 5))
        let recorder = S241Fixture.PolicyRecorder()
        _ = try await pair.store.fileAtomicConflictProposal(
            try S241Fixture.request(pair, decline: recorder.policy(suppress: false)), now: S241Fixture.filedNow)
        let labels = recorder.calls.first?.history.map { $0.label } ?? []
        #expect(Set(labels) == ["withdrawn row", "tombstoned withdrawn", "undeclared raw five"],
                "\(backend): decline history is the withdrawn, superseded and undeclared rows, got \(labels)")
    }
}
