// CommunityReviewTests+ContractShape.swift
//
// Review-family endpoint tests: every review response shape carries the
// contract's required fields.

import Testing
import Foundation
import GeniusLocusKit
@testable import MootCommunityDaemon
@testable import AriaMCP
import LocusKit
import PersistenceKit
import PersistenceKitSQLite
import Mootx01TestSupport

// MARK: - Contract shape validation

@Test("B1-R14: all review response shapes have required contract fields")
func contractShapeValidation() async throws {
    let scratch = try ReviewScratch()
    defer { scratch.remove() }

    let estate1 = try await openEstate(at: scratch.estateURL)
    try await seedDrawer(in: estate1, subject: "Task A", content: "Content")

    let coordinator = CommunityReviewCoordinator(host: scratch.host, layoutURL: scratch.layoutURL)

    // Dashboard: must have "modes" array.
    let dashResult = await coordinator.dashboard(unlock: testUnlock)
    guard let dashSC = extractSC(dashResult) else {
        Issue.record("Missing structuredContent in dashboard response")
        return
    }
    if case .array(_) = dashSC["modes"] { /* ok */ } else {
        Issue.record("Missing or wrong type for 'modes' in dashboard response")
    }

    // ReviewSession: must have all ReviewSession fields.
    let sessionResult = await coordinator.reviewSession(kind: .morning, unlock: testUnlock, now: testNow)
    guard let sessionSC = extractSC(sessionResult),
          case .string(let outcome) = sessionSC["outcome"]
    else {
        Issue.record("Missing structuredContent in review_session response")
        return
    }
    #expect(outcome == "session" || outcome == "blocked")

    if outcome == "session" {
        guard case .object(let session) = sessionSC["session"] else {
            Issue.record("Missing 'session' object in session outcome")
            return
        }
        // Required ReviewSession fields.
        #expect(session["id"] != nil, "Missing 'id'")
        #expect(session["kind"] != nil, "Missing 'kind'")
        #expect(session["generatedAt"] != nil, "Missing 'generatedAt'")
        #expect(session["sourceEstateState"] != nil, "Missing 'sourceEstateState'")
        #expect(session["sections"] != nil, "Missing 'sections'")
        #expect(session["actions"] != nil, "Missing 'actions'")
        #expect(session["duplicateGroups"] != nil, "Missing 'duplicateGroups'")
        #expect(session["completionStatus"] != nil, "Missing 'completionStatus'")

        // sections: each item needs id, title, items.
        if case .array(let sections) = session["sections"] {
            for sec in sections {
                guard case .object(let s) = sec else { continue }
                #expect(s["id"] != nil)
                #expect(s["title"] != nil)
                #expect(s["items"] != nil)
            }
        }

        // actions: each needs id, expectedEffect, isReversible, reversalAvailable.
        if case .array(let actions) = session["actions"] {
            for act in actions {
                guard case .object(let a) = act else { continue }
                #expect(a["id"] != nil)
                #expect(a["expectedEffect"] != nil)
                #expect(a["isReversible"] != nil)
                #expect(a["reversalAvailable"] != nil)
            }
        }

        // completionStatus: needs "state".
        if case .object(let cs) = session["completionStatus"] {
            #expect(cs["state"] != nil, "Missing 'state' in completionStatus")
        }
    }

    // ReviewActionOutcome shapes.
    let applyResult = ReviewActionOutcome.applied.toJSONValue()
    #expect(extractOutcome(applyResult) == "applied")

    let staleResult = ReviewActionOutcome.staleSession.toJSONValue()
    #expect(extractOutcome(staleResult) == "staleSession")

    let conflictResult = ReviewActionOutcome.conflict(reason: "action-conflict").toJSONValue()
    #expect(extractOutcome(conflictResult) == "conflict")
    if let sc = extractSC(conflictResult) {
        #expect(sc["reason"] == .string("action-conflict"))
    }

    let refusedResult = ReviewActionOutcome.refused(reason: "action-refused").toJSONValue()
    #expect(extractOutcome(refusedResult) == "refused")

    // ReviewCompleteOutcome shape.
    let completedReceipt = ReviewCompletionReceipt(sessionID: UUID(), completedAt: testNow, summary: "Done.")
    let completeResult = ReviewCompleteOutcome.completed(receipt: completedReceipt).toJSONValue()
    #expect(extractOutcome(completeResult) == "completed")
    if let sc = extractSC(completeResult),
       case .object(let receipt) = sc["receipt"] {
        #expect(receipt["sessionID"] != nil)
        #expect(receipt["completedAt"] != nil)
        #expect(receipt["summary"] != nil)
    }
}
