// CommunityReviewTestsSupport.swift
//
// Shared helpers for the review-family endpoint tests in the CommunityReviewTests*.swift files:
// a dispatch over a real review coordinator, the outcome discriminator of an MCP result, and
// the stored drawer a session record id names.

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

// MARK: - Test infrastructure

/// Build a CommunityContractDispatch with a real review coordinator.
func makeDispatch(scratch: ReviewScratch) -> CommunityContractDispatch {
    let state = CommunityProviderState(
        instanceIdentifier: UUID(),
        estateIdentifier: UUID()
    )
    let coordinator = CommunityReviewCoordinator(host: scratch.host, layoutURL: scratch.layoutURL)
    return CommunityContractDispatch(
        state: state,
        lifecycle: nil,
        capture: nil,
        review: coordinator
    )
}

/// Extract the "outcome" discriminator from an MCP result.
func extractOutcome(_ result: JSONValue) -> String? {
    guard case .object(let outer) = result,
          case .object(let sc) = outer["structuredContent"],
          case .string(let outcome) = sc["outcome"]
    else { return nil }
    return outcome
}

/// The stored drawer a session's lowercased record id names, in either case.
func storedDrawer(_ estate: Estate, _ id: String) async throws -> Drawer? {
    if let drawer = try await estate.drawerById(rowID: id.uppercased()) { return drawer }
    return try await estate.drawerById(rowID: id)
}
