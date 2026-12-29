// CommunityReviewTests+Refusals.swift
//
// Review-family endpoint tests: a refused apply mutates nothing, apply with an
// unknown actionID is refused, and reversing a never-applied action is refused.

import Testing
import Foundation
import GeniusLocusKit
@testable import MootCommunityDaemon
@testable import AriaMCP
import LocusKit
import PersistenceKit
import PersistenceKitSQLite
import Mootx01TestSupport

// MARK: - Refusal causes zero partial mutation

@Test("B1-R11: refused apply does not mutate estate or sidecar state")
func refusalCausesZeroPartialMutation() async throws {
    let scratch = try ReviewScratch()
    defer { scratch.remove() }

    let estate1 = try await openEstate(at: scratch.estateURL)
    try await seedDrawer(in: estate1, subject: "Task A")

    let coordinator = CommunityReviewCoordinator(host: scratch.host, layoutURL: scratch.layoutURL)

    // Try to apply a completely made-up sessionID → staleSession, no mutation.
    let fakeSessionID = UUID()
    let fakeActionID = UUID()

    let result = await coordinator.applyAction(
        actionID: fakeActionID,
        sessionID: fakeSessionID,
        unlock: testUnlock, now: testNow
    )
    #expect(extractOutcome(result) == "staleSession")

    // Verify: no sidecar file was created (state is still empty).
    let stateURL = scratch.layoutURL.appendingPathComponent("review-state.json")
    let stateExists = FileManager.default.fileExists(atPath: stateURL.path)
    // The sidecar may or may not exist (depends on if dashboard was called).
    // What matters: if it exists, it must NOT contain fakeSessionID.
    if stateExists {
        let data = try Data(contentsOf: stateURL)
        let text = String(decoding: data, as: UTF8.self)
        #expect(!text.contains(fakeSessionID.uuidString.lowercased()),
                "Sidecar must not contain the fake session ID")
    }

    // Also verify the estate was not mutated.
    let drawers = try await estate1.allDrawers()
    #expect(drawers.count == 1, "Estate must still have exactly 1 drawer")
}

// MARK: - Apply on unknown actionID → refused

@Test("B1-R20: apply with an actionID not in the session returns refused")
func applyUnknownActionRefused() async throws {
    let scratch = try ReviewScratch()
    defer { scratch.remove() }

    let estate1 = try await openEstate(at: scratch.estateURL)
    try await seedDrawer(in: estate1, subject: "Task A")

    let coordinator = CommunityReviewCoordinator(host: scratch.host, layoutURL: scratch.layoutURL)

    let sessionResult = await coordinator.reviewSession(kind: .morning, unlock: testUnlock, now: testNow)
    guard let sc = extractSC(sessionResult),
          case .object(let session) = sc["session"],
          case .string(let sessionIDStr) = session["id"],
          let sessionID = UUID(uuidString: sessionIDStr)
    else {
        Issue.record("Could not extract session ID")
        return
    }

    // Use a completely random actionID that isn't in the session.
    let fakeActionID = UUID()
    let result = await coordinator.applyAction(
        actionID: fakeActionID,
        sessionID: sessionID,
        unlock: testUnlock, now: testNow
    )
    #expect(extractOutcome(result) == "refused")
}

// MARK: - Reverse on unapplied action → refused

@Test("B1-R21: reversing an action that was never applied returns refused")
func reverseUnappliedActionRefused() async throws {
    let scratch = try ReviewScratch()
    defer { scratch.remove() }

    let estate1 = try await openEstate(at: scratch.estateURL)
    try await seedDrawer(in: estate1, subject: "Task A")

    let coordinator = CommunityReviewCoordinator(host: scratch.host, layoutURL: scratch.layoutURL)

    let sessionResult = await coordinator.reviewSession(kind: .morning, unlock: testUnlock, now: testNow)
    guard let sc = extractSC(sessionResult),
          case .object(let session) = sc["session"],
          case .string(let sessionIDStr) = session["id"],
          case .array(let actions) = session["actions"],
          case .object(let action) = actions.first,
          case .string(let actionIDStr) = action["id"],
          let sessionID = UUID(uuidString: sessionIDStr),
          let actionID = UUID(uuidString: actionIDStr)
    else {
        Issue.record("Could not extract IDs")
        return
    }

    // Try to reverse without first applying — must be refused.
    let result = await coordinator.reverseAction(actionID: actionID, sessionID: sessionID, unlock: testUnlock)
    #expect(extractOutcome(result) == "refused")
}
