// KGFactVerbTests+TimelineAndSearch.swift
// KGFactVerbTests: tests 6-8, the fact timeline and the active-only fact search (suite declared in KGFactVerbTests.swift).

import Testing
import Foundation
import LocusKit
import SubstrateTypes
import PersistenceKit
import PersistenceKitInMemory
@testable import GeniusLocusKit

extension KGFactVerbTests {
    // MARK: - Test 6: recallKGFactTimeline shows active + retired

    /// File a fact, retire it, then call recallKGFactTimeline.
    /// The timeline must contain BOTH the active history (before retirement)
    /// and the retired entry, time-ordered. The fact is present once — its
    /// state transitions in-place — but it must appear in the timeline
    /// with the retired lifecycle tag (adjectiveBitmap bits 0-5 at/above the
    /// RowState active upper bound, i.e. RowState Cluster B/C).
    /// recallKGFacts (active-only) must NOT show it after retirement.
    @Test("recallKGFactTimeline: retired fact appears in timeline, not in active recall")
    func factTimelineShowsRetiredFact() async throws {
        let (kit, handle) = try await openOneEstate()

        let fact = try await kit.captureKGFact(
            handle,
            subject: "Earth",
            predicate: "orbits",
            object: "Sun",
            sourceDrawerID: "",
            now: testNow
        )

        // Before retirement: both active recall and timeline show the fact.
        let activeBefore = try await kit.recallKGFacts(handle)
        #expect(activeBefore.contains { $0.id == fact.id })

        let timelineBefore = try await kit.recallKGFactTimeline(handle)
        #expect(timelineBefore.contains { $0.id == fact.id })

        // Retire the fact.
        try await kit.retireKGFact(handle, rowID: fact.id, changedBy: "test-actor", now: testNow)

        // After retirement: active recall must NOT show it.
        let activeAfter = try await kit.recallKGFacts(handle)
        #expect(!activeAfter.contains { $0.id == fact.id })

        // After retirement: timeline must show it at/above the active upper
        // bound (adjectiveBitmap bits 0-5 set to State.withdrawn rawValue = 18).
        let timelineAfter = try await kit.recallKGFactTimeline(handle)
        let retiredRow = timelineAfter.first { $0.id == fact.id }
        #expect(retiredRow != nil)
        let stateCluster = (retiredRow?.adjectiveBitmap ?? 0) & 0x3F
        // State.withdrawn rawValue is 18; 18 >= 16 (RowState Cluster B) confirms retired.
        #expect(stateCluster >= Int64(RowState.activeClusterUpperBoundRaw))
    }

    // MARK: - Test 7: fact_timeline entity filter

    /// File two facts with different subjects; recallKGFactTimeline with
    /// entity filter should return only the matching fact.
    @Test("recallKGFactTimeline entity filter: only matching facts returned")
    func factTimelineEntityFilter() async throws {
        let (kit, handle) = try await openOneEstate()

        let factAlice = try await kit.captureKGFact(
            handle,
            subject: "Alice",
            predicate: "worksAt",
            object: "ACME",
            sourceDrawerID: "",
            now: testNow
        )
        let factBob = try await kit.captureKGFact(
            handle,
            subject: "Bob",
            predicate: "worksAt",
            object: "ACME",
            sourceDrawerID: "",
            now: testNow
        )

        // Filter by "Alice" — must return Alice's fact, not Bob's.
        let filtered = try await kit.recallKGFactTimeline(handle, entity: "Alice")
        let ids = filtered.map(\.id)
        #expect(ids.contains(factAlice.id))
        #expect(!ids.contains(factBob.id))
    }

    // MARK: - Test 8: fact_search regression guard (active-only)

    /// Retire a fact; fact_search (recallKGFacts) must not return it.
    /// This is the regression guard ensuring recallKGFacts is unchanged.
    @Test("recallKGFacts regression: active-only — retired fact absent")
    func factSearchActiveOnlyRegression() async throws {
        let (kit, handle) = try await openOneEstate()

        let fact = try await kit.captureKGFact(
            handle,
            subject: "Pluto",
            predicate: "classifiedAs",
            object: "planet",
            sourceDrawerID: "",
            now: testNow
        )

        try await kit.retireKGFact(handle, rowID: fact.id, changedBy: "test-actor", now: testNow)

        // Active-recall must not include the retired fact.
        let active = try await kit.recallKGFacts(handle)
        #expect(!active.contains { $0.id == fact.id })

        // Timeline includes it — the timeline and active paths are distinct.
        let timeline = try await kit.recallKGFactTimeline(handle)
        #expect(timeline.contains { $0.id == fact.id })
    }
}
