// CommunityReviewTests+DuplicateResolution.swift
//
// Review-family endpoint tests: duplicate resolution with a valid groupID and
// choiceID, and refusal to erase a drawer that was ever accepted (LOCUSKIT_SPEC § S-3).

import Testing
import Foundation
import GeniusLocusKit
@testable import MootCommunityDaemon
@testable import AriaMCP
import LocusKit
import PersistenceKit
import PersistenceKitSQLite
import Mootx01TestSupport

// MARK: - Duplicate resolution

@Test("B1-R9: duplicate resolution succeeds with valid groupID + choiceID")
func duplicateResolutionSuccess() async throws {
    let scratch = try ReviewScratch()
    defer { scratch.remove() }

    // Seed two drawers with the same subject to create a duplicate group.
    let estate1 = try await openEstate(at: scratch.estateURL)
    try await seedDrawer(in: estate1, subject: "Research notes", content: "Notes on distributed systems")
    try await seedDrawer(in: estate1, subject: "Research notes", content: "Notes from the RAFT paper")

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

    let resolveResult = await coordinator.resolveDuplicate(
        groupID: groupID,
        choiceID: choiceID,
        sessionID: sessionID,
        unlock: testUnlock, now: testNow
    )
    #expect(extractOutcome(resolveResult) == "applied")

    // Second resolution of the same group → alreadyApplied (idempotent).
    let resolve2 = await coordinator.resolveDuplicate(
        groupID: groupID,
        choiceID: choiceID,
        sessionID: sessionID,
        unlock: testUnlock, now: testNow
    )
    #expect(extractOutcome(resolve2) == "alreadyApplied")
}

/// LOCUSKIT_SPEC § S-3 protects the row: duplicate resolution
/// (`moot_community_review_resolve_duplicate`, an agent-reachable tool) erases
/// the older drawer through the GLK expunge verb, so a pair whose drawers were
/// accepted and then contested is refused. Nothing is erased, so the outcome
/// is `refused` with reason `ever-accepted` and both
/// drawers keep their content. Both are marked so the result does not depend
/// on which one the engine ranks older.
@Test("K1 B: duplicate resolution cannot erase a drawer that was ever accepted")
func duplicateResolutionRefusesAnEverAcceptedDrawer() async throws {
    let scratch = try ReviewScratch()
    defer { scratch.remove() }
    let estate1 = try await openEstate(at: scratch.estateURL)
    let first = try await seedDrawer(in: estate1, subject: "Research notes", content: "Notes on distributed systems")
    let second = try await seedDrawer(in: estate1, subject: "Research notes", content: "Notes from the RAFT paper")
    for drawer in [first, second] {
        try await estate1.mutate(rowID: drawer.id, kind: .correctTrust(.canonical), now: testNow)
        try await estate1.mutate(rowID: drawer.id, kind: .accept, now: testNow)
        try await estate1.mutate(rowID: drawer.id, kind: .contest, now: testNow)
    }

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
    let resolveResult = await coordinator.resolveDuplicate(
        groupID: groupID, choiceID: choiceID, sessionID: sessionID, unlock: testUnlock, now: testNow)
    #expect(extractOutcome(resolveResult) == "refused")
    #expect(extractSC(resolveResult)?["reason"] == .string("ever-accepted"))

    let reread = try await openEstate(at: scratch.estateURL)
    for drawer in [first, second] {
        let after = try #require(try await reread.drawerById(rowID: drawer.id))
        #expect(after.tombstonedAt == nil && after.content == drawer.content, "the drawer survives")
    }
}
