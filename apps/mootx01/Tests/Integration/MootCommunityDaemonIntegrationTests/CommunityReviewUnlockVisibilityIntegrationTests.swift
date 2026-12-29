// CommunityReviewUnlockVisibilityIntegrationTests.swift
//
// The review session under a caller's unlock, end to end: a real SQLite
// LocusKit estate in a temp directory, opened by the real community estate
// host, read by the real review coordinator. Integration by path
// (Tests/Integration/). The pure hidden-count arithmetic is unit-tested in
// MootCommunityDaemonTests/CommunityReviewUnlockHiddenCountTests.swift.

import AriaMCP
import Foundation
import LocusKit
import MootCommunityDaemon
import Mootx01TestSupport
import Testing

/// The view and the resolution agree (LOCUSKIT_SPEC § B-8c): a caller
/// unlocked to `.elevated` is never shown drawers above it, so a pair of
/// `.restricted` duplicates forms no group it could resolve, and both keep
/// their content.
@Test("B-8c: the review hides drawers above the caller's unlock from the session")
func reviewSessionHidesDrawersAboveTheUnlock() async throws {
    let scratch = try ReviewScratch()
    defer { scratch.remove() }
    let estate1 = try await openEstate(at: scratch.estateURL)
    var seeded: [Drawer] = []
    for content in ["Notes on distributed systems", "Notes from the RAFT paper"] {
        let drawer = try await seedDrawer(in: estate1, subject: "Research notes", content: content)
        try await estate1.mutate(rowID: drawer.id, kind: .correctSensitivity(.restricted), now: testNow)
        seeded.append(drawer)
    }

    let coordinator = CommunityReviewCoordinator(host: scratch.host, layoutURL: scratch.layoutURL)
    let session = await coordinator.reviewSession(kind: .morning, unlock: testUnlock, now: testNow)
    #expect(firstDuplicateGroup(session) == nil, "no restricted drawer is offered to an .elevated caller")
    #expect(extractSC(session)?["skippedCount"] == .integer(2), "both hidden restricted drawers are counted (R-363)")
    let reread = try await openEstate(at: scratch.estateURL)
    for drawer in seeded {
        let after = try #require(try await reread.drawerById(rowID: drawer.id))
        #expect(after.tombstonedAt == nil && after.content == drawer.content)
    }
}
