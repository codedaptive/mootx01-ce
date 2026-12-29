// CommunityReviewTests+DuplicateArchive.swift
//
// Review-family endpoint tests: a resolved duplicate group leaves later sessions,
// and Choice 2 (merge-then-archive) archives the older drawer and keeps the newer one.

import Testing
import Foundation
import GeniusLocusKit
@testable import MootCommunityDaemon
@testable import AriaMCP
import LocusKit
import PersistenceKit
import PersistenceKitSQLite
import Mootx01TestSupport

// MARK: - Resolved duplicate disappears from subsequent sessions

/// After resolveDuplicate archives the older drawer, a new session must not
/// surface a duplicate group for the same pair of drawers — the archived
/// (tombstoned) drawer is excluded from the active set, so there is only one
/// active drawer with that subject, and the duplicate group disappears.
@Test("F4: resolved duplicate group does not appear in subsequent session")
func resolvedDuplicateDisappearsFromSubsequentSession() async throws {
    let scratch = try ReviewScratch()
    defer { scratch.remove() }

    // Seed two drawers with the same subject.
    let estate1 = try await openEstate(at: scratch.estateURL)
    try await seedDrawer(in: estate1, subject: "Research notes", content: "First version")
    try await seedDrawer(in: estate1, subject: "Research notes", content: "Second version")

    let coordinator = CommunityReviewCoordinator(host: scratch.host, layoutURL: scratch.layoutURL)

    // Generate a session — must contain a duplicate group.
    let sessionResult = await coordinator.reviewSession(kind: .morning, unlock: testUnlock, now: testNow)
    guard let sc = extractSC(sessionResult),
          case .object(let session) = sc["session"],
          case .string(let sessionIDStr) = session["id"],
          case .array(let groups) = session["duplicateGroups"],
          !groups.isEmpty,
          case .object(let group0) = groups[0],
          case .string(let groupIDStr) = group0["id"],
          case .array(let choices) = group0["choices"],
          !choices.isEmpty,
          case .object(let choice0) = choices[0],
          case .string(let choiceIDStr) = choice0["id"],
          let sessionID = UUID(uuidString: sessionIDStr),
          let groupID = UUID(uuidString: groupIDStr),
          let choiceID = UUID(uuidString: choiceIDStr)
    else {
        Issue.record("No duplicate groups in session or missing IDs")
        return
    }

    // Resolve the duplicate group (Choice 0 = keep newer, archive older).
    let resolveResult = await coordinator.resolveDuplicate(
        groupID: groupID,
        choiceID: choiceID,
        sessionID: sessionID,
        unlock: testUnlock, now: testNow
    )
    #expect(extractOutcome(resolveResult) == "applied",
            "resolution must return applied, got: \(String(describing: resolveResult))")

    // Generate a NEW session with a fresh timestamp.
    // The archived drawer is tombstoned, so only one "Research notes" drawer
    // remains active. No duplicate group should appear.
    let futureNow = testNow.addingTimeInterval(3600)
    let newSessionResult = await coordinator.reviewSession(kind: .morning, unlock: testUnlock, now: futureNow)
    guard let newSC = extractSC(newSessionResult),
          case .object(let newSession) = newSC["session"],
          case .array(let newGroups) = newSession["duplicateGroups"]
    else {
        Issue.record("Could not extract new session")
        return
    }
    #expect(newGroups.isEmpty,
            "duplicate group must be absent after resolution (older drawer archived), got \(newGroups.count) groups")
}

// MARK: - Choice 2 (merge-then-archive) archives older drawer; newer remains active

/// Choice 2 ("Merge content into the newer record and archive the older one.")
/// must archive the older drawer just like Choice 1. The newer drawer must
/// remain active (non-tombstoned) in the estate.
@Test("F4: Choice 2 (merge-then-archive) archives one drawer and preserves the other")
func mergeChoiceArchivesOlderDrawer() async throws {
    let scratch = try ReviewScratch()
    defer { scratch.remove() }

    // Seed two drawers with the same subject.
    let estate1 = try await openEstate(at: scratch.estateURL)
    let drawA = try await seedDrawer(in: estate1, subject: "Meeting notes", content: "Old draft")
    let drawB = try await seedDrawer(in: estate1, subject: "Meeting notes", content: "New draft")

    let coordinator = CommunityReviewCoordinator(host: scratch.host, layoutURL: scratch.layoutURL)

    let sessionResult = await coordinator.reviewSession(kind: .morning, unlock: testUnlock, now: testNow)
    guard let sc = extractSC(sessionResult),
          case .object(let session) = sc["session"],
          case .string(let sessionIDStr) = session["id"],
          case .array(let groups) = session["duplicateGroups"],
          !groups.isEmpty,
          case .object(let group0) = groups[0],
          case .string(let groupIDStr) = group0["id"],
          case .array(let choices) = group0["choices"],
          choices.count >= 2,
          case .object(let choice1) = choices[1],   // Index 1 = merge-then-archive
          case .string(let choiceIDStr) = choice1["id"],
          let sessionID = UUID(uuidString: sessionIDStr),
          let groupID = UUID(uuidString: groupIDStr),
          let choiceID = UUID(uuidString: choiceIDStr)
    else {
        Issue.record("No duplicate groups or missing Choice 2 ID")
        return
    }

    // Resolve with Choice 2 (merge-then-archive).
    let resolveResult = await coordinator.resolveDuplicate(
        groupID: groupID,
        choiceID: choiceID,
        sessionID: sessionID,
        unlock: testUnlock, now: testNow
    )
    #expect(extractOutcome(resolveResult) == "applied",
            "Choice 2 resolution must return applied, got: \(String(describing: resolveResult))")

    // Verify estate state: exactly one drawer must be tombstoned (archived),
    // and exactly one must remain active. Both drawers must still exist in the estate.
    let estate2 = try await openEstate(at: scratch.estateURL)
    let allDrawers = try await estate2.allDrawers()
    let relevantDrawers = allDrawers.filter { $0.id == drawA.id || $0.id == drawB.id }
    let tombstoned = relevantDrawers.filter { $0.tombstonedAt != nil }
    let active = relevantDrawers.filter { $0.tombstonedAt == nil }

    #expect(relevantDrawers.count == 2, "both seeded drawers must still exist in estate (one archived)")
    #expect(tombstoned.count == 1, "exactly one drawer must be tombstoned (the archived duplicate)")
    #expect(active.count == 1, "exactly one drawer must remain active (the kept record)")
}
