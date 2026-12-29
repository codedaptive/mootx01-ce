// CommunityReviewTests+SentinelExclusion.swift
//
// Review-family endpoint tests: system-origin sentinel drawers are excluded from
// review sessions.

import Testing
import Foundation
import GeniusLocusKit
@testable import MootCommunityDaemon
@testable import AriaMCP
import LocusKit
import PersistenceKit
import PersistenceKitSQLite
import Mootx01TestSupport

// MARK: - Sentinel drawers excluded from review sessions (Swift)

/// A system-origin drawer (addedBy prefixed "system:") must be invisible to
/// review sessions — it must not appear as a review item, a review action, or
/// a member of a duplicate group, even if its subject matches a user drawer.
@Test("F11: system-origin sentinel drawers are excluded from review sessions (Swift)")
func sentinelDrawersExcludedFromReviewSwift() async throws {
    let scratch = try ReviewScratch()
    defer { scratch.remove() }

    // Open the estate and seed:
    //   1. A user drawer (addedBy: "review-test-seeder")
    //   2. A system sentinel (addedBy: "system:capture_choices") with the SAME subject
    let estate1 = try await openEstate(at: scratch.estateURL)
    try await seedDrawer(in: estate1, subject: "Research notes", content: "User content")
    // Seed the sentinel directly — same subject to test that no duplicate group forms.
    // Uses addedBy: "system:capture_choices" so the review engine sentinel filter excludes it.
    _ = try await estate1.capture(CaptureFrame(
        content: "system: default capture inbox — initialized by moot_community_capture_choices",
        channel: .typed,
        room: "capture",
        latticeAnchor: .udc("007"),
        addedBy: "system:capture_choices",
        embeddingModelID: "community-capture-v1",
        wing: "personal",
        subject: "Research notes"   // same subject as user drawer — must NOT form a duplicate group
    ), now: try await nextSeedInstant(in: estate1))

    let coordinator = CommunityReviewCoordinator(host: scratch.host, layoutURL: scratch.layoutURL)

    let sessionResult = await coordinator.reviewSession(kind: .morning, unlock: testUnlock, now: testNow)
    guard let sc = extractSC(sessionResult),
          case .object(let session) = sc["session"]
    else {
        Issue.record("Could not extract session")
        return
    }

    // Only ONE item in sections (the user drawer, not the sentinel).
    if case .array(let sections) = session["sections"],
       !sections.isEmpty,
       case .object(let section0) = sections[0],
       case .array(let items) = section0["items"] {
        #expect(items.count == 1,
                "only the user drawer must appear in items; sentinel must be excluded (got \(items.count) items)")
    } else {
        Issue.record("sections or items missing from session")
        return
    }

    // Only ONE action (the user drawer action, not the sentinel action).
    if case .array(let actions) = session["actions"] {
        #expect(actions.count == 1,
                "only the user drawer must generate an action; sentinel must be excluded (got \(actions.count) actions)")
    } else {
        Issue.record("actions missing from session")
        return
    }

    // NO duplicate groups — the shared subject must not form a group when one drawer is a sentinel.
    if case .array(let groups) = session["duplicateGroups"] {
        #expect(groups.isEmpty,
                "no duplicate groups must form when one member is a sentinel (got \(groups.count) groups)")
    } else {
        Issue.record("duplicateGroups missing from session")
        return
    }
}
