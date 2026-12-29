// CommunityReviewTests+Completion.swift
//
// Review-family endpoint tests: the completion receipt survives a new coordinator
// instance, and complete on an unknown session is refused.

import Testing
import Foundation
import GeniusLocusKit
@testable import MootCommunityDaemon
@testable import AriaMCP
import LocusKit
import PersistenceKit
import PersistenceKitSQLite
import Mootx01TestSupport

// MARK: - Completion receipt durability

@Test("B1-R10: completion receipt survives a new coordinator instance (durable across restarts)")
func completionReceiptDurable() async throws {
    let scratch = try ReviewScratch()
    defer { scratch.remove() }

    let estate1 = try await openEstate(at: scratch.estateURL)
    try await seedDrawer(in: estate1, subject: "Task A")

    let coordinator1 = CommunityReviewCoordinator(host: scratch.host, layoutURL: scratch.layoutURL)

    // Generate session.
    let sessionResult = await coordinator1.reviewSession(kind: .morning, unlock: testUnlock, now: testNow)
    guard let sc = extractSC(sessionResult),
          case .object(let session) = sc["session"],
          case .string(let sessionIDStr) = session["id"],
          let sessionID = UUID(uuidString: sessionIDStr)
    else {
        Issue.record("Could not extract session ID")
        return
    }

    // Complete the session.
    let completeResult = await coordinator1.completeSession(sessionID: sessionID, unlock: testUnlock, now: testNow)
    #expect(extractOutcome(completeResult) == "completed")

    // Extract the receipt from the first completion.
    guard let completeSC = extractSC(completeResult),
          case .object(let receipt1) = completeSC["receipt"],
          case .string(let receiptSessionID1) = receipt1["sessionID"]
    else {
        Issue.record("Missing receipt in complete response")
        return
    }

    // DURABILITY CHECK: create a FRESH coordinator (simulates daemon restart).
    let coordinator2 = CommunityReviewCoordinator(host: scratch.host, layoutURL: scratch.layoutURL)

    // The dashboard on the fresh coordinator must show "completed" for morning.
    let dashResult = await coordinator2.dashboard(unlock: testUnlock)
    guard let dashSC = extractSC(dashResult),
          case .array(let modes) = dashSC["modes"],
          case .object(let morningMode) = modes.first,
          case .string(let morningStatus) = morningMode["status"]
    else {
        Issue.record("Could not read dashboard from new coordinator")
        return
    }
    #expect(morningStatus == "completed", "Dashboard should show completed after restart")

    // receipt.sessionID must equal the request sessionID (round-trip invariant).
    #expect(receiptSessionID1 == sessionIDStr, "receipt.sessionID must equal request sessionID")
}

// MARK: - Complete on unknown session → refused

@Test("B1-R18: complete on unknown session returns refused")
func completeUnknownSessionRefused() async throws {
    let scratch = try ReviewScratch()
    defer { scratch.remove() }

    let coordinator = CommunityReviewCoordinator(host: scratch.host, layoutURL: scratch.layoutURL)

    // No session has been generated — any sessionID is unknown.
    let result = await coordinator.completeSession(sessionID: UUID(), unlock: testUnlock, now: testNow)
    #expect(extractOutcome(result) == "refused")
}
