import Foundation
import Testing
import PersistenceKit
@testable import LocusKit

/// SQLite regression coverage for fresh-row digests, exact selection replay,
/// tombstones, the fixed actor and complete, deterministically ordered decline history.
@Suite("S241LegacyRegressionTests", .scratchDirectory)
struct S241LegacyRegressionTests {

    static func describe(_ outcome: AtomicConflictProposalOutcome) -> String {
        S241Fixture.describe(outcome)
    }

    /// Digest freshness: a change to added_by after analysis makes the proposal stale.
    @Test("an added_by change after analysis is stale")
    func added_by_change_after_analysis_is_stale() async throws {
        let f = try await S241Fixture.pair(.sqlite)
        let selected = try S241Fixture.request(source: f.source, target: f.target)
        try await S241Fixture.setColumn(f.storage, drawer: f.source.id, "addedBy", .text("someone-else"))

        let outcome = try await f.store.fileAtomicConflictProposal(selected, now: S241Fixture.filedNow)
        #expect(Self.describe(outcome) == "stale",
                "an added_by change on the source must make the proposal stale, got \(Self.describe(outcome))")
    }

    /// Digest freshness on the target's operational bitmap: a metadata-only change is stale.
    @Test("a target operational bitmap change after analysis is stale")
    func target_operational_bitmap_change_after_analysis_is_stale() async throws {
        let f = try await S241Fixture.pair(.sqlite)
        let selected = try S241Fixture.request(source: f.source, target: f.target)
        try await S241Fixture.setColumn(f.storage, drawer: f.target.id, "operationalBitmap", .bitmap(1 << 50))

        let outcome = try await f.store.fileAtomicConflictProposal(selected, now: S241Fixture.filedNow)
        #expect(Self.describe(outcome) == "stale",
                "an operational bitmap change on the target must make the proposal stale, got \(Self.describe(outcome))")
    }

    /// Digest freshness on the subject.
    @Test("a subject change after analysis is stale")
    func subject_change_after_analysis_is_stale() async throws {
        let f = try await S241Fixture.pair(.sqlite)
        let selected = try S241Fixture.request(source: f.source, target: f.target)
        try await S241Fixture.setColumn(f.storage, drawer: f.target.id, "subject", .text("a subject set after analysis"))

        let outcome = try await f.store.fileAtomicConflictProposal(selected, now: S241Fixture.filedNow)
        #expect(Self.describe(outcome) == "stale",
                "a subject change on the target must make the proposal stale, got \(Self.describe(outcome))")
    }

    /// Replay is an exact match on the selection's replay identity. A withdrawn R@10
    /// settles nothing for an R@1 filing, which must reach the decline policy and file.
    @Test("a withdrawn R@10 does not settle an R@1 filing")
    func r1_request_is_not_settled_by_stored_r10_withdrawal() async throws {
        let f = try await S241Fixture.pair(.sqlite)
        try await f.store.addTunnel(S241Fixture.edge(
            f, label: S241Fixture.stored("tier2:negation_asymmetry@10", replay: S241Fixture.replayTwo), raw: 3))
        let selected = try S241Fixture.request(source: f.source, target: f.target)

        let outcome = try await f.store.fileAtomicConflictProposal(selected, now: S241Fixture.filedNow)
        #expect(Self.describe(outcome) == "created",
                "R@1 is not a replay of a withdrawn R@10; it must file, got \(Self.describe(outcome))")
    }

    /// A tombstoned exact replay settles with no write, whatever its lifecycle.
    @Test("a tombstoned exact replay settles with no write")
    func tombstoned_exact_replay_settles_with_no_write() async throws {
        let f = try await S241Fixture.pair(.sqlite)
        let selected = try S241Fixture.request(source: f.source, target: f.target)
        try await f.store.addTunnel(S241Fixture.edge(
            f, label: S241Fixture.stored(selected.label, replay: selected.replayIdentity), raw: 1,
            tombstonedAt: S241Fixture.tombstone))

        let outcome = try await f.store.fileAtomicConflictProposal(selected, now: S241Fixture.filedNow)
        #expect(Self.describe(outcome) == "settled",
                "a tombstoned exact replay must settle, got \(Self.describe(outcome))")
        #expect(try await S241Fixture.contradicts(f.store).count == 1,
                "a tombstoned exact replay must write nothing")
    }

    /// The filer stamps its fixed actor, whoever the caller is.
    @Test("the filer stamps the fixed ARIA actor")
    func filer_stamps_fixed_actor_not_caller() async throws {
        let f = try await S241Fixture.pair(.sqlite)
        let selected = try S241Fixture.request(source: f.source, target: f.target)

        let outcome = try await f.store.fileAtomicConflictProposal(selected, now: S241Fixture.filedNow)
        let tunnel = try #require(S241Fixture.tunnel(outcome))
        #expect(tunnel.addedBy == "aria-v2-contradiction", "the filer must stamp its fixed actor, got \(tunnel.addedBy)")
    }

    /// A label with no known tier prefix reaches the policy with no tier, never a sentinel.
    @Test("an unprefixed decline label reaches the policy with no tier")
    func unprefixed_history_label_carries_no_tier() async throws {
        let f = try await S241Fixture.pair(.sqlite)
        let label = "earlier note with no tier prefix"
        try await f.store.addTunnel(S241Fixture.edge(f, label: label, raw: 3))
        let recorder = S241Fixture.PolicyRecorder()
        _ = try await f.store.fileAtomicConflictProposal(
            try S241Fixture.request(source: f.source, target: f.target, decline: recorder.policy(suppress: false)),
            now: S241Fixture.filedNow)

        let history = recorder.calls.first?.history ?? []
        #expect(history.contains { $0.label == label && $0.tier == nil },
                "an unprefixed label must be passed with no tier, got \(history)")
    }

    /// Decline history is ordered by filedAt ascending, then id bytes. The later row is
    /// inserted first and carries the smaller id, so insertion and id order both oppose time order.
    @Test("decline history is ordered by filedAt ascending")
    func decline_history_is_filed_at_ordered() async throws {
        let f = try await S241Fixture.pair(.sqlite)
        let early = "tier1:early withdrawn note"
        let late = "tier1:late withdrawn note"
        try await f.store.addTunnel(S241Fixture.edge(
            f, id: "legacy-a-late", label: late, raw: 3, filedAt: S241Fixture.base.addingTimeInterval(10)))
        try await f.store.addTunnel(S241Fixture.edge(
            f, id: "legacy-z-early", label: early, raw: 3, filedAt: S241Fixture.base.addingTimeInterval(5)))
        let recorder = S241Fixture.PolicyRecorder()
        _ = try await f.store.fileAtomicConflictProposal(
            try S241Fixture.request(source: f.source, target: f.target, decline: recorder.policy(suppress: false)),
            now: S241Fixture.filedNow)

        #expect(recorder.calls.first?.history.map { $0.label } == [early, late],
                "decline history must be ordered by filedAt ascending")
    }
}
