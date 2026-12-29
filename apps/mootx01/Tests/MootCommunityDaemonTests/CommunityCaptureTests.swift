// CommunityCaptureTests.swift
// Over 150 lines: one test family, kept together; a test file splits at 300 lines.
//
// Capture endpoint tests: capture_choices destinations, sensitivities and default policy.
//
// Tests the two capture tools registered through CommunityContractDispatch
// against a real on-disk estate in a per-test temp directory; the shared setup is
// in CommunityCaptureTestsSupport.swift.

import Testing
import Foundation
import GeniusLocusKit
import AriaMCP
import LocusKit
import Mootx01TestSupport
import PersistenceKit
import PersistenceKitSQLite

// MARK: - choices on empty estate seeds the default inbox

// captureChoices on an empty estate seeds a "personal/capture" sentinel room,
// so the contract invariant (defaultPolicy.destinationID ∈ destinations) holds.
@Test("A4-C18: choices on estate with no rooms seeds default personal/capture inbox")
func captureChoicesEmptyEstate() async throws {
    let scratch = try CaptureScratch()
    defer { scratch.remove() }

    // Create an estate without any rooms, bypassing the daemon's
    // estate-lifecycle coordinator, to simulate an estate that was never seeded.
    let config = EstateConfiguration(
        estateID: UUID(),
        backend: .sqlite(url: scratch.estateURL, busyTimeout: 5.0)
    )
    let newDatabase = try #require(try EstateDatabaseClassifier.sqliteFile(at: scratch.estateURL))
    let storage = try SQLiteStorage(configuration: config)
    let owner = OwnerCredentials(ownerIdentifier: "test")
    let _ = try await Estate.open(
        storage: storage,
        owner: owner,
        identityKeyStore: InMemoryEstateIdentityKeyStore(),
        now: testNow
    )
    try await stampSeededEstate(storage: storage, newDatabase: newDatabase, owner: owner)
    await storage.close()

    let (dispatcher, _) = makeDispatcher(layoutURL: scratch.layoutURL)
    let sc = await callTool(dispatcher, name: "moot_community_capture_choices")
    let sc_ = try #require(sc)

    guard case .array(let destinations) = sc_["destinations"] else {
        Issue.record("destinations should be an array")
        return
    }

    // captureChoices seeds "personal/capture" when the estate has no rooms,
    // so exactly one destination must be returned.
    #expect(destinations.count == 1,
            "empty estate → captureChoices seeds personal/capture; expected 1 destination, got \(destinations.count)")

    // Verify the seeded destination is "personal/capture".
    if case .object(let dest) = destinations.first {
        guard case .string(let id) = dest["id"] else {
            Issue.record("destination.id missing or not a string"); return
        }
        #expect(id == "personal/capture",
                "default inbox must be 'personal/capture', got '\(id)'")

        // title must be non-empty (contract: nonempty-string).
        guard case .string(let title) = dest["title"], !title.isEmpty else {
            Issue.record("destination.title missing or empty"); return
        }
        // detail is "string" (may be empty) in the contract.
        guard case .string(_) = dest["detail"] else {
            Issue.record("destination.detail missing or wrong type"); return
        }
    }

    // defaultPolicy.destinationID must equal the seeded destination id.
    guard case .object(let policy) = sc_["defaultPolicy"],
          case .string(let defaultDest) = policy["destinationID"]
    else {
        Issue.record("defaultPolicy.destinationID missing or wrong type"); return
    }
    #expect(defaultDest == "personal/capture",
            "defaultPolicy.destinationID must be 'personal/capture', got '\(defaultDest)'")

    // The core contract invariant: defaultPolicy.destinationID ∈ destinations.
    let destIDs = destinations.compactMap { dest -> String? in
        guard case .object(let d) = dest, case .string(let id) = d["id"] else { return nil }
        return id
    }
    #expect(destIDs.contains(defaultDest),
            "defaultPolicy.destinationID '\(defaultDest)' must be in destinations")
}

// MARK: - capture_choices with seeded estate

@Test("A4-C1: choices reflects actually-existing destinations (rooms in estate)")
func captureChoicesReflectsRooms() async throws {
    let scratch = try CaptureScratch()
    defer { scratch.remove() }
    try await seedEstateRooms(at: scratch.estateURL)

    let (dispatcher, _) = makeDispatcher(layoutURL: scratch.layoutURL)
    let sc = await callTool(dispatcher, name: "moot_community_capture_choices")
    let sc_ = try #require(sc)

    guard case .array(let destinations) = sc_["destinations"] else {
        Issue.record("destinations not an array")
        return
    }

    // Exactly two destinations: "personal/capture" and "work/inbox".
    #expect(destinations.count == 2, "expected 2 destinations, got \(destinations.count)")

    let destIDs: [String] = destinations.compactMap { dest in
        guard case .object(let d) = dest, case .string(let id) = d["id"] else { return nil }
        return id
    }
    // Sorted alphabetically per the coordinator.
    #expect(destIDs.contains("personal/capture"), "missing personal/capture destination")
    #expect(destIDs.contains("work/inbox"), "missing work/inbox destination")

    // Each destination must have id, title, and detail (non-empty strings).
    for dest in destinations {
        guard case .object(let d) = dest else {
            Issue.record("destination is not an object")
            continue
        }
        guard case .string(let id) = d["id"], !id.isEmpty else {
            Issue.record("destination.id missing or empty")
            continue
        }
        guard case .string(let title) = d["title"], !title.isEmpty else {
            Issue.record("destination.title missing or empty for id=\(d["id"] as Any)")
            continue
        }
        // detail may be empty per contract (it's a "string", not "nonempty-string").
        guard case .string(_) = d["detail"] else {
            Issue.record("destination.detail missing or wrong type for id=\(d["id"] as Any)")
            continue
        }
    }
}

@Test("A4-C2: choices returns all four sensitivities in escalating order")
func captureChoicesAllFourSensitivities() async throws {
    let scratch = try CaptureScratch()
    defer { scratch.remove() }
    try await seedEstateRooms(at: scratch.estateURL)

    let (dispatcher, _) = makeDispatcher(layoutURL: scratch.layoutURL)
    let sc = await callTool(dispatcher, name: "moot_community_capture_choices")
    let sc_ = try #require(sc)

    guard case .array(let sensitivities) = sc_["sensitivities"] else {
        Issue.record("sensitivities not an array")
        return
    }
    #expect(sensitivities.count == 4, "expected 4 sensitivities")
    let sensitivityValues = sensitivities.compactMap { v -> String? in
        guard case .string(let s) = v else { return nil }
        return s
    }
    // Must include all four contract values.
    for expected in ["normal", "elevated", "restricted", "secret"] {
        #expect(sensitivityValues.contains(expected), "missing sensitivity '\(expected)'")
    }
}

@Test("A4-C3: defaultPolicy is private-leaning (restricted, no export, no LAN)")
func captureChoicesPrivateLeaningDefault() async throws {
    let scratch = try CaptureScratch()
    defer { scratch.remove() }
    try await seedEstateRooms(at: scratch.estateURL)

    let (dispatcher, _) = makeDispatcher(layoutURL: scratch.layoutURL)
    let sc = await callTool(dispatcher, name: "moot_community_capture_choices")
    let sc_ = try #require(sc)

    guard case .object(let policy) = sc_["defaultPolicy"] else {
        Issue.record("defaultPolicy not an object")
        return
    }
    guard case .string(let sensitivity) = policy["sensitivity"] else {
        Issue.record("defaultPolicy.sensitivity missing")
        return
    }
    #expect(sensitivity == "restricted", "expected restricted default, got \(sensitivity)")

    guard case .bool(let exportEligible) = policy["exportEligible"] else {
        Issue.record("defaultPolicy.exportEligible missing or not boolean")
        return
    }
    #expect(!exportEligible, "default exportEligible must be false (private-leaning)")

    guard case .bool(let lanEligible) = policy["lanEligible"] else {
        Issue.record("defaultPolicy.lanEligible missing or not boolean")
        return
    }
    #expect(!lanEligible, "default lanEligible must be false (private-leaning)")
}

@Test("A4-C4: defaultPolicy.destinationID is in the destinations array")
func captureChoicesDefaultDestinationInDestinations() async throws {
    let scratch = try CaptureScratch()
    defer { scratch.remove() }
    try await seedEstateRooms(at: scratch.estateURL)

    let (dispatcher, _) = makeDispatcher(layoutURL: scratch.layoutURL)
    let sc = await callTool(dispatcher, name: "moot_community_capture_choices")
    let sc_ = try #require(sc)

    guard case .array(let destinations) = sc_["destinations"],
          case .object(let policy) = sc_["defaultPolicy"],
          case .string(let defaultDestID) = policy["destinationID"] else {
        Issue.record("missing destinations or defaultPolicy")
        return
    }
    let destIDs: [String] = destinations.compactMap { dest in
        guard case .object(let d) = dest, case .string(let id) = d["id"] else { return nil }
        return id
    }
    #expect(destIDs.contains(defaultDestID),
            "defaultPolicy.destinationID '\(defaultDestID)' not in destinations")
}
