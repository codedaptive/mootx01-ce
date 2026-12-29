// CommunityReviewTests+DuplicatePartialResolution.swift
//
// Review-family endpoint tests: a duplicate resolution that keeps a
// once-accepted drawer is reported as partiallyApplied.

import Testing
import Foundation
import GeniusLocusKit
@testable import MootCommunityDaemon
@testable import AriaMCP
import LocusKit
import PersistenceKit
import PersistenceKitSQLite
import Mootx01TestSupport

/// A duplicate resolution that erases one older drawer and keeps another
/// (once accepted, LOCUSKIT_SPEC § S-3) is partial, never `applied`. The kept id
/// is reported, the group counts as resolved, and a retry is `alreadyApplied`.
@Test("R-DUP A: a resolution that keeps a once-accepted drawer is reported as partiallyApplied")
func duplicateResolutionThatKeepsADrawerIsPartial() async throws {
    let scratch = try ReviewScratch()
    defer { scratch.remove() }
    let estate1 = try await openEstate(at: scratch.estateURL)
    for content in ["Notes on distributed systems", "Notes from the RAFT paper", "Notes on Paxos"] {
        try await seedDrawer(in: estate1, subject: "Research notes", content: content)
    }
    let coordinator = CommunityReviewCoordinator(host: scratch.host, layoutURL: scratch.layoutURL)
    // The engine's order (newest first) names the oldest drawer; mark it once
    // accepted, then open the session the resolution runs against.
    let probe = try #require(firstDuplicateGroup(await coordinator.reviewSession(kind: .morning, unlock: testUnlock, now: testNow)))
    #expect(probe.records.count == 3)
    let oldest = try #require(probe.records.last), middle = probe.records[1]
    // The session lowercases ids; the estate stores them as captured.
    let oldestID = try #require(try await storedDrawer(estate1, oldest)?.id)
    try await estate1.mutate(rowID: oldestID, kind: .correctTrust(.canonical), now: testNow)
    try await estate1.mutate(rowID: oldestID, kind: .accept, now: testNow)
    try await estate1.mutate(rowID: oldestID, kind: .contest, now: testNow)
    let live = try #require(firstDuplicateGroup(await coordinator.reviewSession(kind: .weekly, unlock: testUnlock, now: testNow)))
    #expect(live.records == probe.records)

    let resolved = await coordinator.resolveDuplicate(groupID: live.group, choiceID: live.choice,
                                                      sessionID: live.session, unlock: testUnlock, now: testNow)
    #expect(extractOutcome(resolved) == "partiallyApplied")
    #expect(extractSC(resolved)?["keptMemoryIDs"] == .array([.string(oldest)]))

    let reread = try await openEstate(at: scratch.estateURL)
    let kept = try #require(try await reread.drawerById(rowID: oldestID))
    #expect(kept.tombstonedAt == nil, "the once-accepted drawer is kept")
    let middleRow = try await storedDrawer(reread, middle)
    #expect(middleRow?.tombstonedAt != nil, "the other older drawer is erased")

    let retry = await coordinator.resolveDuplicate(groupID: live.group, choiceID: live.choice,
                                                   sessionID: live.session, unlock: testUnlock, now: testNow)
    #expect(extractOutcome(retry) == "alreadyApplied")
}
