// CommunityEstateLifecycleTests.swift
// Estate-lifecycle endpoint tests: inspect, create and reopen of an estate.
//
// Tests the six estate-lifecycle tools registered through CommunityContractDispatch
// against a real on-disk estate in a per-test temp directory. Never touches the
// production estate; all estate I/O is to a LifecycleScratch temp dir. Shared setup
// is in CommunityEstateLifecycleTestsSupport.swift; the other families are in the
// +Recovery, +Migration and +Contract files.
//
// Test coverage:
//   fresh root → inspect returns needsCreation
//   create → ready state with a real estate UUID
//   create when NOT needsCreation → blocked{action-refused}
//   reopen → ready state with the SAME estate UUID

import Testing
import Foundation
@testable import AriaMCP

// MARK: - fresh root → needsCreation

@Test("A3-E1: fresh root ⇒ inspect returns needsCreation")
func freshRootReturnsNeedsCreation() async throws {
    let scratch = try LifecycleScratch()
    defer { scratch.remove() }
    let (dispatcher, _) = makeLifecycleDispatcher(layoutURL: scratch.layoutURL)

    let sc = await callTool(dispatcher, name: "moot_community_estate_inspect")
    #expect(stateString(sc) == "needsCreation", "Fresh layout with no estate should return needsCreation")
    assertValidEstateLifecycleShape(sc, context: "A3-E1 inspect")
}

// MARK: - create → ready with identity

// slow: end-to-end product validation (live estate, FDC build)
@Test("A3-E2: create ⇒ ready state with real estate UUID")
func createReturnsReadyWithIdentity() async throws {
    let scratch = try LifecycleScratch()
    defer { scratch.remove() }
    let (dispatcher, _) = makeLifecycleDispatcher(layoutURL: scratch.layoutURL)

    let sc = await callTool(
        dispatcher,
        name: "moot_community_estate_create",
        arguments: .object(["name": .string("Test Estate")])
    )
    #expect(stateString(sc) == "ready", "Create on fresh layout should return ready")
    // Verify receipt is present and contains a real estate UUID.
    guard case .object(let receipt) = sc?["receipt"],
          case .object(let estate) = receipt["estate"],
          case .string(let estateID) = estate["id"] else {
        Issue.record("A3-E2: missing receipt.estate.id in ready state")
        return
    }
    // The estate UUID must be a real UUID, not all-zeros.
    let parsedUUID = UUID(uuidString: estateID)
    #expect(parsedUUID != nil, "estate.id must be a valid UUID string")
    #expect(parsedUUID != UUID(uuidString: "00000000-0000-0000-0000-000000000000"),
            "estate.id must not be all-zeros")
    // The name must match what we passed.
    guard case .string(let returnedName) = estate["name"] else {
        Issue.record("A3-E2: estate.name missing")
        return
    }
    #expect(returnedName == "Test Estate", "estate.name must match the create argument")
    assertValidEstateLifecycleShape(sc, context: "A3-E2 create")
}

// MARK: - create when NOT needsCreation → blocked

// slow: end-to-end product validation (live estate, FDC build)
@Test("A3-E3: create when NOT needsCreation ⇒ blocked{action-refused}")
func createWhenAlreadyExistsIsRefused() async throws {
    let scratch = try LifecycleScratch()
    defer { scratch.remove() }
    let (dispatcher, _) = makeLifecycleDispatcher(layoutURL: scratch.layoutURL)

    // First create succeeds.
    let sc1 = await callTool(
        dispatcher, name: "moot_community_estate_create",
        arguments: .object(["name": .string("First")])
    )
    #expect(stateString(sc1) == "ready", "First create must succeed")

    // Second create must be refused.
    let sc2 = await callTool(
        dispatcher, name: "moot_community_estate_create",
        arguments: .object(["name": .string("Second")])
    )
    #expect(stateString(sc2) == "blocked", "Second create must be refused")
    guard case .string(let reason) = sc2?["reason"] else {
        Issue.record("A3-E3: missing reason in blocked state")
        return
    }
    #expect(reason == "action-refused", "blocked reason must be action-refused, not \(reason)")
    assertValidEstateLifecycleShape(sc2, context: "A3-E3 second-create")
}

// MARK: - reopen → ready with same identity

// slow: end-to-end product validation (live estate, FDC build)
@Test("A3-E4: reopen ⇒ ready state with the SAME estate UUID")
func lifecycleReopenReturnsSameIdentity() async throws {
    let scratch = try LifecycleScratch()
    defer { scratch.remove() }

    // Coordinator A: create the estate.
    let (dispA, _) = makeLifecycleDispatcher(layoutURL: scratch.layoutURL)
    let sc1 = await callTool(
        dispA, name: "moot_community_estate_create",
        arguments: .object(["name": .string("Reopen Test")])
    )
    guard case .object(let receipt1) = sc1?["receipt"],
          case .object(let estate1) = receipt1["estate"],
          case .string(let uuid1) = estate1["id"] else {
        Issue.record("A3-E4: create did not return estate.id")
        return
    }

    // Coordinator B: new instance, same layout — simulates a daemon restart.
    let (dispB, _) = makeLifecycleDispatcher(layoutURL: scratch.layoutURL)
    let sc2 = await callTool(dispB, name: "moot_community_estate_inspect")
    #expect(stateString(sc2) == "ready", "Reopen must return ready")
    guard case .object(let receipt2) = sc2?["receipt"],
          case .object(let estate2) = receipt2["estate"],
          case .string(let uuid2) = estate2["id"] else {
        Issue.record("A3-E4: inspect did not return estate.id")
        return
    }
    #expect(uuid1 == uuid2, "Estate UUID must be stable across reopen (CORE-01): uuid1=\(uuid1) uuid2=\(uuid2)")
    assertValidEstateLifecycleShape(sc2, context: "A3-E4 reopen")
}
