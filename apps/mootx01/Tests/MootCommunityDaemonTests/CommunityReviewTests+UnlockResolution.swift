// CommunityReviewTests+UnlockResolution.swift
//
// Review-family endpoint tests (LOCUSKIT_SPEC § B-8c): duplicate resolution under
// a .secret unlock, and a lineage record above the caller's unlock skipped and counted.

import Testing
import Foundation
import GeniusLocusKit
@testable import MootCommunityDaemon
@testable import AriaMCP
import LocusKit
import PersistenceKit
import PersistenceKitSQLite
import Mootx01TestSupport

/// LOCUSKIT_SPEC § B-8c: the review resolves under the
/// caller's real unlock. A caller unlocked to `.secret` is shown a pair of
/// `.secret` duplicates (above `.elevated`) and the resolution tombstones the
/// older one and keeps the newer: `applied`.
@Test("B-8c: duplicate resolution tombstones a drawer above .elevated under a .secret unlock")
func duplicateResolutionActsOnADrawerAboveElevated() async throws {
    let scratch = try ReviewScratch()
    defer { scratch.remove() }
    let estate1 = try await openEstate(at: scratch.estateURL)
    for content in ["Notes on distributed systems", "Notes from the RAFT paper"] {
        let drawer = try await seedDrawer(in: estate1, subject: "Research notes", content: content)
        try await estate1.mutate(rowID: drawer.id, kind: .correctSensitivity(.secret), now: testNow)
    }
    let secretUnlock = CommunityReviewUnlock(maximumSensitivity: .secret, exportableOnly: false)

    let coordinator = CommunityReviewCoordinator(host: scratch.host, layoutURL: scratch.layoutURL)
    let group = try #require(firstDuplicateGroup(
        await coordinator.reviewSession(kind: .morning, unlock: secretUnlock, now: testNow)))
    #expect(group.records.count == 2, "a .secret caller is shown both secret drawers")
    let resolveResult = await coordinator.resolveDuplicate(
        groupID: group.group, choiceID: group.choice, sessionID: group.session,
        unlock: secretUnlock, now: testNow)
    #expect(extractOutcome(resolveResult) == "applied", "got \(resolveResult)")

    let reread = try await openEstate(at: scratch.estateURL)
    let newest = try #require(try await storedDrawer(reread, group.records[0]))
    let older = try #require(try await storedDrawer(reread, group.records[1]))
    #expect(older.adjectiveSensitivity == .secret)
    #expect(older.tombstonedAt != nil && older.content.isEmpty, "the older secret drawer is tombstoned")
    #expect(newest.tombstonedAt == nil && !newest.content.isEmpty, "the newer drawer is kept")
}

/// The skip path (LOCUSKIT_SPEC § B-8c): under an `.elevated` unlock, the
/// older duplicate's lineage holds a `.restricted` earlier version. The
/// resolution tombstones the older duplicate, skips the restricted version
/// and counts it (`skippedCount` 1, never named), and the outcome is partial.
@Test("B-8c: a lineage record above the caller's unlock is skipped and counted, the resolution is partial")
func duplicateResolutionSkipsAndCountsARecordAboveTheUnlock() async throws {
    let scratch = try ReviewScratch()
    defer { scratch.remove() }
    let estate1 = try await openEstate(at: scratch.estateURL)
    // The restricted earlier version, superseded by the older duplicate below.
    let earlier = try await seedDrawer(in: estate1, subject: "Earlier draft", content: "A restricted earlier draft")
    try await estate1.mutate(rowID: earlier.id, kind: .correctSensitivity(.restricted), now: testNow)
    _ = try await estate1.capture(CaptureFrame(
        content: "Notes on distributed systems", channel: .typed, room: "inbox",
        latticeAnchor: .udc("001"), addedBy: "review-test-seeder", embeddingModelID: "test-model-v1",
        lineageID: earlier.lineageID, wing: "test", subject: "Research notes"),
        now: try await nextSeedInstant(in: estate1))
    _ = try await seedDrawer(in: estate1, subject: "Research notes", content: "Notes from the RAFT paper")

    let coordinator = CommunityReviewCoordinator(host: scratch.host, layoutURL: scratch.layoutURL)
    let group = try #require(firstDuplicateGroup(
        await coordinator.reviewSession(kind: .morning, unlock: testUnlock, now: testNow)))
    #expect(group.records.count == 2)
    let resolved = await coordinator.resolveDuplicate(
        groupID: group.group, choiceID: group.choice, sessionID: group.session,
        unlock: testUnlock, now: testNow)
    #expect(extractOutcome(resolved) == "partiallyApplied", "got \(resolved)")
    #expect(extractSC(resolved)?["skippedCount"] == .integer(1), "the restricted version is counted")
    #expect(extractSC(resolved)?["keptMemoryIDs"] == .array([]), "a skipped record is never named")

    let reread = try await openEstate(at: scratch.estateURL)
    let earlierAfter = try #require(try await reread.drawerById(rowID: earlier.id))
    #expect(earlierAfter.tombstonedAt == nil && earlierAfter.content == "A restricted earlier draft",
            "the restricted version keeps its content")
    let older = try #require(try await storedDrawer(reread, group.records[1]))
    #expect(older.tombstonedAt != nil, "the older duplicate within the unlock is tombstoned")
}
