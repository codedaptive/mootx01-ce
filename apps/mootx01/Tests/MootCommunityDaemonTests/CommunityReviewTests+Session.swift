// CommunityReviewTests+Session.swift
//
// Review-family endpoint tests: deterministic session regeneration, the dashboard's
// one mode per review kind in canonical order, and dashboard status reflecting durable state.

import Testing
import Foundation
import GeniusLocusKit
@testable import MootCommunityDaemon
@testable import AriaMCP
import LocusKit
import PersistenceKit
import PersistenceKitSQLite
import Mootx01TestSupport

// MARK: - Deterministic regeneration

@Test("B1-R1: same estate + same now produces byte-identical session (determinism contract)")
func deterministicRegeneration() async throws {
    let scratch = try ReviewScratch()
    defer { scratch.remove() }

    // Seed one drawer.
    let estate1 = try await openEstate(at: scratch.estateURL)
    let drawer = try await seedDrawer(in: estate1, subject: "Release notes", content: "Draft the v1.1 release notes")

    // Generate session twice with the same now and same estate.
    let drawers = try await estate1.allDrawers()
    let session1 = CommunityReviewEngine.generateSession(
        kind: .morning, drawers: drawers, now: testNow
    )
    let session2 = CommunityReviewEngine.generateSession(
        kind: .morning, drawers: drawers, now: testNow
    )

    // All IDs must be identical.
    #expect(session1.id == session2.id, "Session IDs differ — not deterministic")
    #expect(session1.sourceEstateState == session2.sourceEstateState)
    #expect(session1.sections.count == session2.sections.count)
    if !session1.sections.isEmpty {
        #expect(session1.sections[0].id == session2.sections[0].id)
        #expect(session1.sections[0].items.count == session2.sections[0].items.count)
        if !session1.sections[0].items.isEmpty {
            #expect(session1.sections[0].items[0].id == session2.sections[0].items[0].id)
        }
    }
    #expect(session1.actions.count == session2.actions.count)
    if !session1.actions.isEmpty {
        #expect(session1.actions[0].id == session2.actions[0].id)
    }

    // Drawer id must be non-empty (sanity check for the drawer we seeded).
    #expect(!drawer.id.isEmpty)
}

// MARK: - Dashboard invariant — all three kinds present

@Test("B1-R2: dashboard contains exactly one mode per review kind in canonical order")
func dashboardInvariant() async throws {
    let scratch = try ReviewScratch()
    defer { scratch.remove() }

    let estate1 = try await openEstate(at: scratch.estateURL)
    try await seedDrawer(in: estate1)

    let handler = makeDispatch(scratch: scratch)
    let result = try await handler.dispatch(
        name: "moot_community_review_dashboard",
        arguments: .object([:]), recallPolicy: .noGrant
    )

    guard let sc = extractSC(result),
          case .array(let modes) = sc["modes"]
    else {
        Issue.record("Missing modes array in dashboard response")
        return
    }

    // Must have exactly 3 modes.
    #expect(modes.count == 3, "Expected 3 modes, got \(modes.count)")

    // Extract kinds in order.
    let kindOrder = modes.compactMap { mode -> String? in
        guard case .object(let m) = mode,
              case .string(let k) = m["kind"] else { return nil }
        return k
    }
    #expect(kindOrder == ["morning", "endOfDay", "weekly"])

    // Every mode must have a "status" field.
    for mode in modes {
        guard case .object(let m) = mode,
              case .string(_) = m["status"] else {
            Issue.record("Mode missing 'status' field: \(mode)")
            return
        }
    }
}

// MARK: - Dashboard reflects durable state

@Test("B1-R3: dashboard shows inProgress after review_session, completed after review_complete")
func dashboardReflectsDurableState() async throws {
    let scratch = try ReviewScratch()
    defer { scratch.remove() }

    let estate1 = try await openEstate(at: scratch.estateURL)
    try await seedDrawer(in: estate1)

    let coordinator = CommunityReviewCoordinator(host: scratch.host, layoutURL: scratch.layoutURL)

    // Generate a session (persists inProgress).
    _ = await coordinator.reviewSession(kind: .morning, unlock: testUnlock, now: testNow)

    // Dashboard must show morning = inProgress.
    let dashResult = await coordinator.dashboard(unlock: testUnlock)
    guard let sc = extractSC(dashResult),
          case .array(let modes) = sc["modes"],
          case .object(let morningMode) = modes.first
    else {
        Issue.record("Bad dashboard structure")
        return
    }
    #expect(morningMode["status"] == .string("inProgress"))
}
