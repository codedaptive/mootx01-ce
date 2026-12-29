// CommunityReviewTests+ToolDispatch.swift
//
// Review-family endpoint tests: unknown argument fields fail closed (invalidParams),
// review tools without a coordinator answer blocked or refused, and all six review tools
// appear in communityToolList.

import Testing
import Foundation
import GeniusLocusKit
@testable import MootCommunityDaemon
@testable import AriaMCP
import LocusKit
import PersistenceKit
import PersistenceKitSQLite
import Mootx01TestSupport
import ServingLib

// MARK: - Unknown argument fields fail closed

@Test("B1-R12: unknown argument fields in review tools return invalidParams")
func unknownFieldsFailClosed() async throws {
    let scratch = try ReviewScratch()
    defer { scratch.remove() }

    let handler = makeDispatch(scratch: scratch)

    // review_session with unknown field.
    do {
        _ = try await handler.dispatch(
            name: "moot_community_review_session",
            arguments: .object(["kind": .string("morning"), "extra": .string("field")]), recallPolicy: .noGrant
        )
        Issue.record("Expected invalidParams for unknown field in review_session")
    } catch let e as JSONRPCError {
        #expect(e.code == JSONRPCErrorCode.invalidParams)
    }

    // review_session with invalid kind value.
    do {
        _ = try await handler.dispatch(
            name: "moot_community_review_session",
            arguments: .object(["kind": .string("invalid-kind")]), recallPolicy: .noGrant
        )
        Issue.record("Expected invalidParams for invalid kind value")
    } catch let e as JSONRPCError {
        #expect(e.code == JSONRPCErrorCode.invalidParams)
    }

    // review_apply with unknown field.
    do {
        _ = try await handler.dispatch(
            name: "moot_community_review_apply",
            arguments: .object([
                "actionID": .string(UUID().uuidString),
                "sessionID": .string(UUID().uuidString),
                "bogus": .string("extra"),
            ]), recallPolicy: .noGrant
        )
        Issue.record("Expected invalidParams for unknown field in review_apply")
    } catch let e as JSONRPCError {
        #expect(e.code == JSONRPCErrorCode.invalidParams)
    }

    // review_complete with unknown field.
    do {
        _ = try await handler.dispatch(
            name: "moot_community_review_complete",
            arguments: .object([
                "sessionID": .string(UUID().uuidString),
                "extra": .string("field"),
            ]), recallPolicy: .noGrant
        )
        Issue.record("Expected invalidParams for unknown field in review_complete")
    } catch let e as JSONRPCError {
        #expect(e.code == JSONRPCErrorCode.invalidParams)
    }
}

// MARK: - Missing coordinator returns blocked

@Test("B1-R13: review tools without coordinator return blocked{daemon-blocked} or refused{daemon-blocked}")
func missingCoordinatorReturnsBlocked() async throws {
    let state = CommunityProviderState(
        instanceIdentifier: UUID(), estateIdentifier: UUID()
    )
    // No review coordinator injected.
    let handler = CommunityContractDispatch(state: state)

    // review_session must return blocked{daemon-blocked}.
    let sessionResult = try await handler.dispatch(
        name: "moot_community_review_session",
        arguments: .object(["kind": .string("morning")]), recallPolicy: .noGrant
    )
    #expect(extractOutcome(sessionResult) == "blocked")
    if let sc = extractSC(sessionResult) {
        #expect(sc["reason"] == .string("daemon-blocked"))
    }

    // review_dashboard must return blocked{daemon-blocked} (via ReviewDashboard wrapper).
    let dashResult = try await handler.dispatch(
        name: "moot_community_review_dashboard",
        arguments: .object([:]), recallPolicy: .noGrant
    )
    // Dashboard returns ReviewDashboard (modes), not ReviewSessionOutcome.
    // When coordinator is nil, it returns reviewSessionUnavailable = blocked{daemon-blocked}.
    #expect(extractOutcome(dashResult) == "blocked")

    // review_apply must return refused{daemon-blocked}.
    let applyResult = try await handler.dispatch(
        name: "moot_community_review_apply",
        arguments: .object([
            "actionID": .string(UUID().uuidString),
            "sessionID": .string(UUID().uuidString),
        ]), recallPolicy: .noGrant
    )
    #expect(extractOutcome(applyResult) == "refused")
}

// MARK: - Six review tools in communityToolList

@Test("B1-R16: all six review tools appear in communityToolList")
func sixReviewToolsInToolList() throws {
    let scratch = try ReviewScratch()
    defer { scratch.remove() }
    let handler = makeDispatch(scratch: scratch)

    let toolNames = Set(handler.communityToolList.map(\.name))
    let expectedTools = [
        "moot_community_review_dashboard",
        "moot_community_review_session",
        "moot_community_review_apply",
        "moot_community_review_reverse",
        "moot_community_review_resolve_duplicate",
        "moot_community_review_complete",
    ]
    for name in expectedTools {
        #expect(toolNames.contains(name), "Missing tool: \(name)")
    }
    // Total: 1 identity + 6 estate + 2 capture + 6 review = 15.
    // (With review coordinator injected.)
    #expect(handler.communityToolList.count == 15,
            "Expected 15 tools (1 identity + 6 estate + 2 capture + 6 review), got \(handler.communityToolList.count)")
}
