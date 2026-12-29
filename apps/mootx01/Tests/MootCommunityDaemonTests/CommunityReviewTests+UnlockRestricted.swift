// CommunityReviewTests+UnlockRestricted.swift
//
// Review-family endpoint tests (LOCUSKIT_SPEC § B-8c): a restricted exportable-only
// session resolves nothing above its unlock and skips a private lineage version.

import Testing
import Foundation
import GeniusLocusKit
@testable import MootCommunityDaemon
@testable import AriaMCP
import LocusKit
import PersistenceKit
import PersistenceKitSQLite
import Mootx01TestSupport

/// A restricted session (exportable-only at `.elevated`, the LAN session's
/// posture) resolves nothing above its unlock. The owner, unlocked to
/// `.secret`, opens a session over a pair of secret private duplicates; the
/// restricted caller is shown no group, and its resolution of the owner's
/// group ids tombstones nothing. Both drawers keep their content.
@Test("B-8c: a restricted exportable-only session resolves nothing above its unlock")
func restrictedSessionResolvesNothingAboveItsUnlock() async throws {
    let scratch = try ReviewScratch()
    defer { scratch.remove() }
    let estate1 = try await openEstate(at: scratch.estateURL)
    var seeded: [Drawer] = []
    for content in ["Notes on distributed systems", "Notes from the RAFT paper"] {
        let drawer = try await seedDrawer(in: estate1, subject: "Research notes", content: content)
        try await estate1.mutate(rowID: drawer.id, kind: .correctSensitivity(.secret), now: testNow)
        seeded.append(drawer)
    }
    let ownerUnlock = CommunityReviewUnlock(maximumSensitivity: .secret, exportableOnly: false)
    let restricted = CommunityReviewUnlock(FirstPartyRecallPolicy(
        maximumSensitivity: .elevated, exportability: .exportableOnly))
    #expect(restricted == CommunityReviewUnlock(maximumSensitivity: .elevated, exportableOnly: true))

    let coordinator = CommunityReviewCoordinator(host: scratch.host, layoutURL: scratch.layoutURL)
    let ownerGroup = try #require(firstDuplicateGroup(
        await coordinator.reviewSession(kind: .morning, unlock: ownerUnlock, now: testNow)))
    #expect(firstDuplicateGroup(
        await coordinator.reviewSession(kind: .morning, unlock: restricted, now: testNow)) == nil,
        "the restricted session is shown no secret drawer")
    let attempt = await coordinator.resolveDuplicate(
        groupID: ownerGroup.group, choiceID: ownerGroup.choice, sessionID: ownerGroup.session,
        unlock: restricted, now: testNow)
    #expect(extractOutcome(attempt) != "applied" && extractOutcome(attempt) != "partiallyApplied",
            "nothing is resolved above the unlock: \(attempt)")

    let reread = try await openEstate(at: scratch.estateURL)
    for drawer in seeded {
        let after = try #require(try await reread.drawerById(rowID: drawer.id))
        #expect(after.tombstonedAt == nil && after.content == drawer.content, "the secret drawer survives")
    }
}

/// The exportable-only half of the caller's unlock reaches the tombstone:
/// a restricted session (exportable-only at
/// `.elevated`) resolves a pair of public normal duplicates whose older one's
/// lineage holds a private normal earlier version. The older duplicate is
/// tombstoned; the private version is skipped and counted, never named, and
/// keeps its content.
@Test("B-8c: a restricted session skips and counts a private lineage version, never tombstones it")
func restrictedSessionSkipsAPrivateLineageVersion() async throws {
    let scratch = try ReviewScratch()
    defer { scratch.remove() }
    let estate1 = try await openEstate(at: scratch.estateURL)
    func frame(_ content: String, subject: String, exportability: AdjectiveExportability,
               lineage: LineageID? = nil) -> CaptureFrame {
        CaptureFrame(content: content, channel: .typed, room: "inbox", latticeAnchor: .udc("001"),
                     addedBy: "review-test-seeder", embeddingModelID: "test-model-v1",
                     lineageID: lineage, exportability: exportability, wing: "test", subject: subject)
    }
    let earlier = try await estate1.capture(frame("A private earlier draft", subject: "Earlier draft",
                                                  exportability: .private_),
                                           now: try await nextSeedInstant(in: estate1))
    _ = try await estate1.capture(frame("Notes on distributed systems", subject: "Research notes",
                                        exportability: .public_, lineage: earlier.lineageID),
                                 now: try await nextSeedInstant(in: estate1))
    _ = try await estate1.capture(frame("Notes from the RAFT paper", subject: "Research notes",
                                        exportability: .public_),
                                 now: try await nextSeedInstant(in: estate1))
    let restricted = CommunityReviewUnlock(maximumSensitivity: .elevated, exportableOnly: true)

    let coordinator = CommunityReviewCoordinator(host: scratch.host, layoutURL: scratch.layoutURL)
    let group = try #require(firstDuplicateGroup(
        await coordinator.reviewSession(kind: .morning, unlock: restricted, now: testNow)))
    let resolved = await coordinator.resolveDuplicate(
        groupID: group.group, choiceID: group.choice, sessionID: group.session,
        unlock: restricted, now: testNow)
    #expect(extractOutcome(resolved) == "partiallyApplied", "got \(resolved)")
    #expect(extractSC(resolved)?["skippedCount"] == .integer(1), "the private version is counted")
    #expect(extractSC(resolved)?["keptMemoryIDs"] == .array([]), "a skipped record is never named")

    let reread = try await openEstate(at: scratch.estateURL)
    let earlierAfter = try #require(try await reread.drawerById(rowID: earlier.id))
    #expect(earlierAfter.tombstonedAt == nil && earlierAfter.content == "A private earlier draft",
            "the private version keeps its content")
}
