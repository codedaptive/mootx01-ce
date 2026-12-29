// S241ProposalFilingTests+FilingClockAndActor.swift: the filing clock, actor and observer-clock tests of S241ProposalFilingTests.

import Foundation
import PersistenceKit
import Testing
@testable import LocusKit

extension S241ProposalFilingTests {

    /// A single filing and a single-element batch take the explicit clock, and the
    /// created edge carries it. Batch answers keep the stored tunnel, not a restamped one.
    @Test
    func estate_files_single_and_batch_with_now() async throws {
        let (estate, pair) = try await S241Fixture.estatePair()
        let request = try S241Fixture.request(pair)
        let created = try await estate.fileAtomicConflictProposal(request, now: S241Fixture.filedNow)
        #expect(S241Fixture.tunnel(created)?.filedAt == S241Fixture.filedNow, "the single filer stamps its now")

        let batch = try await estate.fileAtomicConflictProposals(
            [request], now: S241Fixture.base.addingTimeInterval(9))
        guard case .filed(let outcomes) = batch, outcomes.count == 1, case .existing(let tunnel) = outcomes[0] else {
            Issue.record("the one-element batch must answer existing for the replayed pair")
            return
        }
        #expect(tunnel.filedAt == S241Fixture.filedNow, "a replay is not restamped")
    }

    @Test(arguments: Backend.allCases)
    func actor_is_fixed_aria_v2_contradiction(_ backend: Backend) async throws {
        let single = try await S241Fixture.pair(backend)
        let outcome = try await single.store.fileAtomicConflictProposal(
            try S241Fixture.request(single), now: S241Fixture.filedNow)
        #expect(S241Fixture.tunnel(outcome)?.addedBy == "aria-v2-contradiction", "\(backend): the single filer's actor is fixed")

        let batched = try await S241Fixture.pair(backend)
        let batch = try await batched.store.fileAtomicConflictProposals(
            [try S241Fixture.request(batched)], now: S241Fixture.filedNow)
        guard case .filed(let outcomes) = batch, case .created(let tunnel)? = outcomes.first else {
            Issue.record("a fresh pair must file in the batch")
            return
        }
        #expect(tunnel.addedBy == "aria-v2-contradiction", "\(backend): the batch filer's actor is fixed")
    }

    @Test(arguments: Backend.allCases)
    func filed_at_follows_now_and_replay_is_not_restamped(_ backend: Backend) async throws {
        let pair = try await S241Fixture.pair(backend)
        let request = try S241Fixture.request(pair)
        let first = try await pair.store.fileAtomicConflictProposal(request, now: S241Fixture.base.addingTimeInterval(1))
        #expect(S241Fixture.tunnel(first)?.filedAt == S241Fixture.base.addingTimeInterval(1),
                "\(backend): a created edge is stamped with now")

        let replay = try await pair.store.fileAtomicConflictProposal(request, now: S241Fixture.base.addingTimeInterval(9))
        #expect(S241Fixture.describe(replay) == "existing", "\(backend): the second filing replays")
        #expect(S241Fixture.tunnel(replay)?.filedAt == S241Fixture.base.addingTimeInterval(1),
                "\(backend): a replay keeps the stored filedAt")
        #expect(try await S241Fixture.contradicts(pair.store).count == 1, "\(backend): the replay writes nothing")
    }

    /// The batch hands every observer session the batch now, once per transaction.
    @Test(arguments: Backend.allCases)
    func legacy_observer_finish_gets_the_batch_clock(_ backend: Backend) async throws {
        let pair = try await S241Fixture.pair(backend)
        let observer = S241ClockObserver()
        let installed = await pair.store.installSourceMutationObserver(backing: pair.storage, observer: observer)
        #expect(installed, "\(backend): the clock observer installs on the fixture storage")
        let now = S241Fixture.base.addingTimeInterval(2.5)
        _ = try await pair.store.fileAtomicConflictProposals([try S241Fixture.request(pair)], now: now)
        #expect(observer.finishes == [now], "\(backend): finish receives exactly the batch now")
        #expect(observer.observes.allSatisfy { $0 == now }, "\(backend): every observe receives the batch now")
    }
}
