// CommunityReviewTests+Apply.swift
//
// Review-family endpoint tests: apply/retry idempotency (alreadyApplied on exact retry)
// and staleSession when the estate changes after session generation.

import Testing
import Foundation
import GeniusLocusKit
@testable import MootCommunityDaemon
@testable import AriaMCP
import LocusKit
import PersistenceKit
import PersistenceKitSQLite
import Mootx01TestSupport

// MARK: - Apply / retry idempotency

@Test("B1-R4: applying the same actionID twice returns applied then alreadyApplied")
func applyRetryIdempotency() async throws {
    let scratch = try ReviewScratch()
    defer { scratch.remove() }

    let estate1 = try await openEstate(at: scratch.estateURL)
    try await seedDrawer(in: estate1, subject: "Task A")

    let coordinator = CommunityReviewCoordinator(host: scratch.host, layoutURL: scratch.layoutURL)

    // Generate session.
    let sessionResult = await coordinator.reviewSession(kind: .morning, unlock: testUnlock, now: testNow)
    guard let sc = extractSC(sessionResult),
          case .object(let session) = sc["session"],
          case .string(let sessionIDStr) = session["id"],
          case .array(let actions) = session["actions"],
          case .object(let action0) = actions.first,
          case .string(let actionIDStr) = action0["id"],
          let sessionID = UUID(uuidString: sessionIDStr),
          let actionID = UUID(uuidString: actionIDStr)
    else {
        Issue.record("Could not extract session/action IDs")
        return
    }

    // First apply → "applied".
    let apply1 = await coordinator.applyAction(actionID: actionID, sessionID: sessionID, unlock: testUnlock, now: testNow)
    #expect(extractOutcome(apply1) == "applied")

    // Second apply (exact retry) → "alreadyApplied".
    let apply2 = await coordinator.applyAction(actionID: actionID, sessionID: sessionID, unlock: testUnlock, now: testNow)
    #expect(extractOutcome(apply2) == "alreadyApplied")
}

// MARK: - Stale session after estate mutation

@Test("B1-R5: apply returns staleSession when estate changes after session generation")
func staleSessionAfterEstateMutation() async throws {
    let scratch = try ReviewScratch()
    defer { scratch.remove() }

    let estate1 = try await openEstate(at: scratch.estateURL)
    try await seedDrawer(in: estate1, subject: "Task A")

    let coordinator = CommunityReviewCoordinator(host: scratch.host, layoutURL: scratch.layoutURL)

    // Generate session BEFORE adding a new drawer.
    let sessionResult = await coordinator.reviewSession(kind: .morning, unlock: testUnlock, now: testNow)
    guard let sc = extractSC(sessionResult),
          case .object(let session) = sc["session"],
          case .string(let sessionIDStr) = session["id"],
          case .array(let actions) = session["actions"],
          case .object(let action0) = actions.first,
          case .string(let actionIDStr) = action0["id"],
          let sessionID = UUID(uuidString: sessionIDStr),
          let actionID = UUID(uuidString: actionIDStr)
    else {
        Issue.record("Could not extract session/action IDs")
        return
    }

    // MUTATE the estate: add another drawer after session generation.
    // This changes the estate fingerprint and should make the session stale.
    let estate2 = try await openEstate(at: scratch.estateURL)
    try await seedDrawer(in: estate2, subject: "New task after session")

    // Apply the action → must return staleSession (fingerprint mismatch).
    // Note: we clear the coordinator's cached estate by creating a new one
    // that will read the updated estate on next access.
    let freshCoordinator = CommunityReviewCoordinator(host: scratch.host, layoutURL: scratch.layoutURL)
    // Read the state from the existing coordinator (it wrote the session) but use
    // the fresh coordinator which opens a new estate connection.
    let applyResult = await freshCoordinator.applyAction(
        actionID: actionID,
        sessionID: sessionID,
        unlock: testUnlock, now: testNow
    )
    #expect(extractOutcome(applyResult) == "staleSession",
            "Expected staleSession after estate mutation; got \(extractOutcome(applyResult) ?? "nil")")
}
