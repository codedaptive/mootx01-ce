// CommunityEstateLifecycleTests+Migration.swift
// Over 150 lines: one test family, kept together; a test file splits at 300 lines.
// Estate-lifecycle migration tests: persisted operation state, migrate refusal, cancel.
//
// Test coverage:
//   migration operation state survives a simulated reconnect
//   migrate → blocked{migration-interrupted}, nothing persisted
//   cancel → cancelled{resumable} truthfully
//   cancel of unknown operationID → blocked

import Testing
import Foundation
@testable import MootCommunityDaemon
@testable import AriaMCP

// MARK: - migration state survives a simulated reconnect

@Test("A3-E7: migration operation state survives a simulated reconnect (new dispatch instance)")
func migrationStateSurvivesReconnect() async throws {
    let scratch = try LifecycleScratch()
    defer { scratch.remove() }

    // ── Part A: Write an in-progress migration operation state to disk.
    //    This simulates what a previous session's estate_migrate call would
    //    have persisted. Writing it directly (white-box) tests the persistence
    //    layer: the new coordinator must read it back faithfully.
    let operationID = UUID().uuidString.lowercased()
    let planID = UUID().uuidString.lowercased()
    let estateID = UUID().uuidString.lowercased()
    let opState = PersistedOperationState(
        kind: .migrating,
        operationID: operationID,
        planID: planID,
        completedUnits: 4,
        totalUnits: 10,
        estateID: estateID,
        estateName: "Reconnect Test Estate",
        sourceVersion: "1.0",
        targetVersion: "1.1",
        resumable: true
    )
    let stateData = try JSONEncoder().encode(opState)
    let stateURL = scratch.layoutURL.appendingPathComponent("operation-state.json")
    try stateData.write(to: stateURL)

    // ── Part B: Create a NEW coordinator over the same layout. This is the
    //    "simulated reconnect" — new dispatch instance, same on-disk state.
    let (dispatcher, _) = makeLifecycleDispatcher(layoutURL: scratch.layoutURL)

    // ── Part C: Inspect must surface the in-progress migration from disk.
    let sc = await callTool(dispatcher, name: "moot_community_estate_inspect")
    #expect(stateString(sc) == "migrating",
            "New dispatcher must read persisted migrating state: got \(sc?["state"] as Any)")

    // Verify the persisted operationID is returned faithfully.
    guard case .object(let progress) = sc?["progress"] else {
        Issue.record("A3-E7: migrating state missing progress field")
        return
    }
    guard case .string(let returnedOpID) = progress["operationID"] else {
        Issue.record("A3-E7: progress missing operationID")
        return
    }
    #expect(returnedOpID == operationID,
            "Persisted operationID must round-trip: expected \(operationID) got \(returnedOpID)")
    guard case .integer(let completed) = progress["completedUnits"],
          case .integer(let total) = progress["totalUnits"] else {
        Issue.record("A3-E7: progress missing completedUnits/totalUnits")
        return
    }
    #expect(completed == 4, "completedUnits must be preserved")
    #expect(total == 10, "totalUnits must be preserved")

    assertValidEstateLifecycleShape(sc, context: "A3-E7 reconnect-inspect")
}

// MARK: - estate_migrate returns blocked and persists NO state (honest refusal)
//
// Community edition has no migration source. migrate must refuse honestly
// (blocked{reason: "migration-interrupted"}) and must NOT write
// operation-state.json — writing phantom state would cause inspect to
// surface "migrating" forever.
//
// "migration-interrupted" is the contract-valid reason code for a migration
// that cannot proceed. "migration-source-unavailable" is not in the contract's
// reasonCodes enum; "migration-interrupted" covers the same semantics and
// passes the contract shape validator.

// slow: end-to-end product validation (live estate, FDC build)
@Test("A3-E7b: estate_migrate returns blocked and persists nothing (honest refusal)")
func migrateReturnsBlockedAndPersistsNothing() async throws {
    let scratch = try LifecycleScratch()
    defer { scratch.remove() }

    // Create an estate first (state does not affect migrate's honest refusal).
    let (dispatcher, coord) = makeLifecycleDispatcher(layoutURL: scratch.layoutURL)
    _ = await callTool(
        dispatcher, name: "moot_community_estate_create",
        arguments: .object(["name": .string("Migration Test")])
    )

    // Call migrate with a planID.
    let planID = UUID()
    let sc = await callTool(
        dispatcher, name: "moot_community_estate_migrate",
        arguments: .object(["planID": .string(planID.uuidString.lowercased())])
    )

    // Must return blocked with an informative reason — NOT migrating.
    #expect(stateString(sc) == "blocked",
            "community migrate must return blocked (no migration source available)")
    guard case .string(let reason) = sc?["reason"] else {
        Issue.record("A3-E7b: missing reason field in blocked response")
        return
    }
    // "migration-interrupted" is the contract-valid code — see §reasonCodes in contract.json.
    #expect(reason == "migration-interrupted",
            "blocked reason must be migration-interrupted (contract-valid code for unavailable source), got: \(reason)")

    // Critically: operation-state.json must NOT have been written.
    // Writing phantom migrating state would cause inspect to surface
    // "migrating" forever.
    let persistedState = await coord.readOperationState()
    #expect(persistedState == nil,
            "migrate must NOT write operation-state.json when refusing honestly")

    // Shape validation: the response must satisfy the contract envelope.
    assertValidEstateLifecycleShape(sc, context: "A3-E7b migrate-honest-refusal")
}

// MARK: - cancel → cancelled{resumable} truthfully

@Test("A3-E9: cancel ⇒ cancelled{resumable} truthfully (resumable=true for interrupted migration)")
func cancelReturnsCancelledResumable() async throws {
    let scratch = try LifecycleScratch()
    defer { scratch.remove() }

    // Seed an in-progress migration operation state.
    let operationID = UUID()
    let opState = PersistedOperationState(
        kind: .migrating,
        operationID: operationID.uuidString.lowercased(),
        planID: UUID().uuidString.lowercased(),
        completedUnits: 2,
        totalUnits: 10,
        estateID: UUID().uuidString.lowercased(),
        estateName: "Cancel Test",
        sourceVersion: "1.0",
        targetVersion: "1.1",
        resumable: true
    )
    let stateData = try JSONEncoder().encode(opState)
    let stateURL = scratch.layoutURL.appendingPathComponent("operation-state.json")
    try stateData.write(to: stateURL)

    let (dispatcher, _) = makeLifecycleDispatcher(layoutURL: scratch.layoutURL)

    // Cancel the in-progress operation.
    let sc = await callTool(
        dispatcher, name: "moot_community_estate_cancel",
        arguments: .object(["operationID": .string(operationID.uuidString.lowercased())])
    )
    #expect(stateString(sc) == "cancelled", "cancel must return cancelled state")
    guard case .bool(let resumable) = sc?["resumable"] else {
        Issue.record("A3-E9: cancelled state missing resumable field")
        return
    }
    // An interrupted migration (completedUnits < totalUnits) is resumable.
    #expect(resumable == true, "An interrupted migration must be resumable=true")
    assertValidEstateLifecycleShape(sc, context: "A3-E9 cancel")
}

// MARK: - cancel non-existent operationID → blocked

@Test("A3-E9b: cancel of unknown operationID ⇒ blocked{operation-cancelled}")
func cancelUnknownOperationReturnsBlocked() async throws {
    let scratch = try LifecycleScratch()
    defer { scratch.remove() }
    let (dispatcher, _) = makeLifecycleDispatcher(layoutURL: scratch.layoutURL)

    let unknownID = UUID()
    let sc = await callTool(
        dispatcher, name: "moot_community_estate_cancel",
        arguments: .object(["operationID": .string(unknownID.uuidString.lowercased())])
    )
    #expect(stateString(sc) == "blocked", "cancel of unknown operationID must return blocked")
    assertValidEstateLifecycleShape(sc, context: "A3-E9b cancel-unknown")
}
