// CommunityReviewTests+Reversal.swift
//
// Review-family endpoint tests: reversal after apply, re-reversal refused, and
// conflict when a reversed action is applied after the estate changed.

import Testing
import Foundation
import GeniusLocusKit
@testable import MootCommunityDaemon
@testable import AriaMCP
import LocusKit
import PersistenceKit
import PersistenceKitSQLite
import Mootx01TestSupport

// MARK: - Reversal success

@Test("B1-R6: reversalAvailable is true after apply and false at initial generation")
func reversalSuccessAfterApply() async throws {
    let scratch = try ReviewScratch()
    defer { scratch.remove() }

    let estate1 = try await openEstate(at: scratch.estateURL)
    try await seedDrawer(in: estate1, subject: "Task A")

    let coordinator = CommunityReviewCoordinator(host: scratch.host, layoutURL: scratch.layoutURL)

    // Generate session.
    let sessionResult1 = await coordinator.reviewSession(kind: .morning, unlock: testUnlock, now: testNow)
    guard let sc1 = extractSC(sessionResult1),
          case .object(let session1) = sc1["session"],
          case .array(let actions1) = session1["actions"],
          case .object(let action1) = actions1.first,
          case .string(let actionIDStr) = action1["id"],
          case .string(let sessionIDStr) = session1["id"],
          let actionID = UUID(uuidString: actionIDStr),
          let sessionID = UUID(uuidString: sessionIDStr)
    else {
        Issue.record("Could not extract IDs")
        return
    }

    // Initially reversalAvailable = false.
    #expect(action1["reversalAvailable"] == .bool(false))

    // Apply the action.
    let applyResult = await coordinator.applyAction(actionID: actionID, sessionID: sessionID, unlock: testUnlock, now: testNow)
    #expect(extractOutcome(applyResult) == "applied")

    // After apply, reverse should succeed.
    let reverseResult = await coordinator.reverseAction(actionID: actionID, sessionID: sessionID, unlock: testUnlock)
    #expect(extractOutcome(reverseResult) == "applied")
}

// MARK: - Re-reversal refused

@Test("B1-R7: reversing an already-reversed action returns refused")
func reReversalRefused() async throws {
    let scratch = try ReviewScratch()
    defer { scratch.remove() }

    let estate1 = try await openEstate(at: scratch.estateURL)
    try await seedDrawer(in: estate1, subject: "Task A")

    let coordinator = CommunityReviewCoordinator(host: scratch.host, layoutURL: scratch.layoutURL)

    // Generate session, apply, then reverse.
    let sessionResult = await coordinator.reviewSession(kind: .morning, unlock: testUnlock, now: testNow)
    guard let sc = extractSC(sessionResult),
          case .object(let session) = sc["session"],
          case .array(let actions) = session["actions"],
          case .object(let action) = actions.first,
          case .string(let actionIDStr) = action["id"],
          case .string(let sessionIDStr) = session["id"],
          let actionID = UUID(uuidString: actionIDStr),
          let sessionID = UUID(uuidString: sessionIDStr)
    else {
        Issue.record("Could not extract IDs")
        return
    }

    _ = await coordinator.applyAction(actionID: actionID, sessionID: sessionID, unlock: testUnlock, now: testNow)
    _ = await coordinator.reverseAction(actionID: actionID, sessionID: sessionID, unlock: testUnlock)

    // Second reversal → refused (not applied any more).
    let reverse2 = await coordinator.reverseAction(actionID: actionID, sessionID: sessionID, unlock: testUnlock)
    #expect(extractOutcome(reverse2) == "refused")
}

// MARK: - Conflict after reversal + estate change

@Test("B1-R8: applying a reversed action returns conflict when estate changed")
func conflictAfterReversalAndEstateChange() async throws {
    let scratch = try ReviewScratch()
    defer { scratch.remove() }

    let estate1 = try await openEstate(at: scratch.estateURL)
    try await seedDrawer(in: estate1, subject: "Task A")

    let coordinator = CommunityReviewCoordinator(host: scratch.host, layoutURL: scratch.layoutURL)

    // Generate session, apply action, reverse action.
    let sessionResult = await coordinator.reviewSession(kind: .morning, unlock: testUnlock, now: testNow)
    guard let sc = extractSC(sessionResult),
          case .object(let session) = sc["session"],
          case .array(let actions) = session["actions"],
          case .object(let action) = actions.first,
          case .string(let actionIDStr) = action["id"],
          case .string(let sessionIDStr) = session["id"],
          let actionID = UUID(uuidString: actionIDStr),
          let sessionID = UUID(uuidString: sessionIDStr)
    else {
        Issue.record("Could not extract IDs")
        return
    }

    _ = await coordinator.applyAction(actionID: actionID, sessionID: sessionID, unlock: testUnlock, now: testNow)
    _ = await coordinator.reverseAction(actionID: actionID, sessionID: sessionID, unlock: testUnlock)

    // Now mutate the estate (changes fingerprint).
    let estate2 = try await openEstate(at: scratch.estateURL)
    try await seedDrawer(in: estate2, subject: "New task added after reversal")

    // Fresh coordinator to force new estate connection.
    let freshCoordinator = CommunityReviewCoordinator(host: scratch.host, layoutURL: scratch.layoutURL)

    // Re-apply the reversed action → must return conflict (estate changed + was reversed).
    let reApplyResult = await freshCoordinator.applyAction(
        actionID: actionID,
        sessionID: sessionID,
        unlock: testUnlock, now: testNow
    )
    #expect(extractOutcome(reApplyResult) == "conflict",
            "Expected conflict after reversal + estate change; got \(extractOutcome(reApplyResult) ?? "nil")")
}
