// CommunityCaptureTests+Apply.swift
//
// Capture endpoint tests: a valid capture is applied and persisted with its policy.
//
// Tests the two capture tools registered through CommunityContractDispatch
// against a real on-disk estate in a per-test temp directory; the shared setup is
// in CommunityCaptureTestsSupport.swift.

import Testing
import Foundation
import AriaMCP
import LocusKit
import Mootx01TestSupport
import PersistenceKit
import PersistenceKitSQLite
import ServingLib

// MARK: - capture applies and persists

@Test("A4-C5: capture to valid destination returns applied{recordID, effectivePolicy}")
func captureToValidDestinationApplied() async throws {
    let scratch = try CaptureScratch()
    defer { scratch.remove() }
    try await seedEstateRooms(at: scratch.estateURL)

    let (dispatcher, _) = makeDispatcher(layoutURL: scratch.layoutURL)

    let args = JSONValue.object([
        "requestID": .string("30000000-0000-0000-0000-000000000001"),
        "subject": .string("Test subject"),
        "content": .string("Test capture content."),
        "destinationID": .string("work/inbox"),
        "sensitivity": .string("elevated"),
        "exportEligible": .bool(true),
        "lanEligible": .bool(false),
    ])
    let sc = await callTool(dispatcher, name: "moot_community_capture", arguments: args)
    let sc_ = try #require(sc)

    guard case .string(let outcome) = sc_["outcome"] else {
        Issue.record("outcome field missing: \(sc_)")
        return
    }
    #expect(outcome == "applied", "expected applied, got \(outcome)")

    // recordID must be a valid UUID string.
    guard case .string(let recordIDStr) = sc_["recordID"],
          let _ = UUID(uuidString: recordIDStr) else {
        Issue.record("recordID missing or not a valid UUID: \(sc_["recordID"] as Any)")
        return
    }

    // effectivePolicy must carry the same values we supplied.
    guard case .object(let policy) = sc_["effectivePolicy"] else {
        Issue.record("effectivePolicy missing or not an object")
        return
    }
    guard case .object(let dest) = policy["destination"],
          case .string(let destID) = dest["id"] else {
        Issue.record("effectivePolicy.destination missing")
        return
    }
    #expect(destID == "work/inbox", "effectivePolicy destination should be work/inbox")

    guard case .string(let sensitivity) = policy["sensitivity"] else {
        Issue.record("effectivePolicy.sensitivity missing")
        return
    }
    #expect(sensitivity == "elevated")

    guard case .bool(let exportEligible) = policy["exportEligible"],
          case .bool(let lanEligible) = policy["lanEligible"] else {
        Issue.record("effectivePolicy export/LAN missing")
        return
    }
    #expect(exportEligible == true)
    #expect(lanEligible == false)
}

@Test("A4-C6: capture persists drawer — downstream query reads same effective policy")
func capturePersistsDrawerDownstreamQuery() async throws {
    let scratch = try CaptureScratch()
    defer { scratch.remove() }
    try await seedEstateRooms(at: scratch.estateURL)

    let (dispatcher, _) = makeDispatcher(layoutURL: scratch.layoutURL)

    // Capture a record.
    let requestID = UUID().uuidString.lowercased()
    let args = JSONValue.object([
        "requestID": .string(requestID),
        "subject": .string("Downstream query test"),
        "content": .string("This record must be readable from estate state."),
        "destinationID": .string("personal/capture"),
        "sensitivity": .string("restricted"),
        "exportEligible": .bool(false),
        "lanEligible": .bool(false),
    ])
    let sc = await callTool(dispatcher, name: "moot_community_capture", arguments: args)
    let sc_ = try #require(sc)

    guard case .string(let outcome) = sc_["outcome"], outcome == "applied" else {
        Issue.record("expected applied outcome: \(sc_)")
        return
    }
    guard case .string(let recordIDStr) = sc_["recordID"],
          let recordID = UUID(uuidString: recordIDStr) else {
        Issue.record("recordID missing")
        return
    }

    // Downstream query: open the estate directly and verify the drawer exists
    // in the correct room with the correct sensitivity.
    let config = EstateConfiguration(
        estateID: UUID(),
        backend: .sqlite(url: scratch.estateURL, busyTimeout: 5.0)
    )
    let storage = try SQLiteStorage(configuration: config)
    let estate = try await Estate.open(
        storage: storage,
        owner: OwnerCredentials(ownerIdentifier: "downstream-query"),
        identityKeyStore: InMemoryEstateIdentityKeyStore(),
        now: testNow
    )
    defer { Task { await storage.close() } }

    // The drawer should be in the "personal" wing, "capture" room.
    let drawers = try await estate.drawersIn(wing: "personal", room: "capture")
    let capturedDrawer = drawers.first(where: { $0.id == recordID.uuidString.lowercased()
        || $0.id == recordID.uuidString })

    #expect(capturedDrawer != nil, "drawer \(recordIDStr) not found in personal/capture")

    if let drawer = capturedDrawer {
        // Verify sensitivity: restricted = raw 32 at bits 6–11 of adjectiveBitmap.
        #expect(drawer.adjectiveSensitivity == .restricted,
                "drawer sensitivity should be restricted, got \(drawer.adjectiveSensitivity)")
        // Verify exportability: false → private_ (raw 0).
        #expect(drawer.exportability == .private_,
                "drawer exportability should be private_, got \(drawer.exportability)")
    }
}
