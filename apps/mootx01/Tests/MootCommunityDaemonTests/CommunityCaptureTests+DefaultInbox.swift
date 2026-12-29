// CommunityCaptureTests+DefaultInbox.swift
// Over 150 lines: one test family, kept together; a test file splits at 300 lines.
//
// Capture endpoint tests: choices on an empty estate seeds the default personal/capture inbox once.
//
// Tests the two capture tools registered through CommunityContractDispatch
// against a real on-disk estate in a per-test temp directory; the shared setup is
// in CommunityCaptureTestsSupport.swift.

import Testing
import Foundation
import AriaMCP
import ServingLib

// MARK: - Default-inbox seeding tests
//
// CommunityCaptureCoordinator seeds a "personal/capture" sentinel room on the
// first captureChoices call against an empty estate.

@Test("A4-C19: fresh empty estate → choices() yields non-empty valid default")
func defaultInboxSeedingYieldsValidDefault() async throws {
    let scratch = try await makeEmptyEstate()
    defer { scratch.remove() }

    let (dispatcher, _) = makeDispatcher(layoutURL: scratch.layoutURL)
    let sc = await callTool(dispatcher, name: "moot_community_capture_choices")
    let sc_ = try #require(sc)

    // Destinations must be non-empty after seeding.
    guard case .array(let destinations) = sc_["destinations"], !destinations.isEmpty else {
        Issue.record("A4-C19: destinations must be non-empty after seeding empty estate")
        return
    }

    // defaultPolicy.destinationID must be a non-empty string.
    guard case .object(let policy) = sc_["defaultPolicy"],
          case .string(let defaultDest) = policy["destinationID"],
          !defaultDest.isEmpty
    else {
        Issue.record("A4-C19: defaultPolicy.destinationID must be non-empty")
        return
    }

    // The critical contract invariant: defaultPolicy.destinationID ∈ destinations.
    let destIDs = destinations.compactMap { d -> String? in
        guard case .object(let o) = d, case .string(let id) = o["id"] else { return nil }
        return id
    }
    #expect(destIDs.contains(defaultDest),
            "A4-C19: contract invariant violated — defaultPolicy.destinationID '\(defaultDest)' not in destinations \(destIDs)")

    // Default must be the private-leaning "personal/capture" inbox.
    #expect(defaultDest == "personal/capture",
            "A4-C19: default destination must be 'personal/capture', got '\(defaultDest)'")

    // defaultPolicy must be private-leaning: restricted, no export, no LAN.
    guard case .string(let sensitivity) = policy["sensitivity"] else {
        Issue.record("A4-C19: defaultPolicy.sensitivity missing"); return
    }
    #expect(sensitivity == "restricted", "A4-C19: default sensitivity must be 'restricted'")
    guard case .bool(let exportEligible) = policy["exportEligible"],
          case .bool(let lanEligible) = policy["lanEligible"]
    else {
        Issue.record("A4-C19: defaultPolicy export/LAN flags missing"); return
    }
    #expect(!exportEligible, "A4-C19: default exportEligible must be false")
    #expect(!lanEligible, "A4-C19: default lanEligible must be false")
}

@Test("A4-C20: repeated choices() calls on empty estate create no duplicate rooms")
func defaultInboxSeedingIsIdempotent() async throws {
    let scratch = try await makeEmptyEstate()
    defer { scratch.remove() }

    let (dispatcher, _) = makeDispatcher(layoutURL: scratch.layoutURL)

    // Call captureChoices three times in a row.
    for callIndex in 1...3 {
        let sc = await callTool(dispatcher, name: "moot_community_capture_choices")
        guard let sc_ = sc else {
            Issue.record("A4-C20: captureChoices call \(callIndex) returned nil"); return
        }
        guard case .array(let destinations) = sc_["destinations"] else {
            Issue.record("A4-C20: call \(callIndex) destinations not an array"); return
        }
        // Every call must return exactly one destination (the seeded default inbox).
        // Duplicate seeding would produce >1 room.
        #expect(destinations.count == 1,
                "A4-C20: call \(callIndex) must return exactly 1 destination (no duplicates), got \(destinations.count)")
    }

    // Verify at the estate level: exactly 1 drawer (the sentinel) in personal/capture.
    let drawerCount = try await countDrawers(in: scratch.estateURL, wing: "personal", room: "capture")
    #expect(drawerCount == 1,
            "A4-C20: exactly 1 sentinel drawer must exist in personal/capture, got \(drawerCount)")
}

@Test("A4-C21: default inbox survives a new coordinator instance (stable across restarts)")
func defaultInboxSurvivesNewCoordinatorInstance() async throws {
    let scratch = try await makeEmptyEstate()
    defer { scratch.remove() }

    // First coordinator: seeds the default inbox.
    let (dispatcher1, _) = makeDispatcher(layoutURL: scratch.layoutURL)
    let sc1 = await callTool(dispatcher1, name: "moot_community_capture_choices")
    guard let sc1_ = sc1,
          case .array(let dests1) = sc1_["destinations"],
          case .object(let first1) = dests1.first,
          case .string(let id1) = first1["id"]
    else {
        Issue.record("A4-C21: first coordinator choices() failed"); return
    }
    #expect(id1 == "personal/capture", "A4-C21: first coordinator must seed personal/capture")

    // Second coordinator over the SAME layout directory — simulates a daemon restart.
    // It must find the seeded room without re-seeding.
    let (dispatcher2, _) = makeDispatcher(layoutURL: scratch.layoutURL)
    let sc2 = await callTool(dispatcher2, name: "moot_community_capture_choices")
    guard let sc2_ = sc2,
          case .array(let dests2) = sc2_["destinations"],
          case .object(let first2) = dests2.first,
          case .string(let id2) = first2["id"]
    else {
        Issue.record("A4-C21: second coordinator choices() failed"); return
    }
    #expect(id2 == "personal/capture", "A4-C21: second coordinator must see same default destination")

    // Drawer count must still be 1 (second coordinator must NOT re-seed).
    let drawerCount = try await countDrawers(in: scratch.estateURL, wing: "personal", room: "capture")
    #expect(drawerCount == 1,
            "A4-C21: daemon restart must not create duplicate sentinel drawer, got \(drawerCount)")
}

@Test("A4-C22: capture to seeded default destination succeeds end-to-end")
func captureToSeededDefaultSucceeds() async throws {
    let scratch = try await makeEmptyEstate()
    defer { scratch.remove() }

    let (dispatcher, _) = makeDispatcher(layoutURL: scratch.layoutURL)

    // Seed by calling choices first (triggers seeding).
    let choicesSC = await callTool(dispatcher, name: "moot_community_capture_choices")
    guard let choicesSC_ = choicesSC,
          case .object(let policy) = choicesSC_["defaultPolicy"],
          case .string(let defaultDest) = policy["destinationID"],
          defaultDest == "personal/capture"
    else {
        Issue.record("A4-C22: choices() did not seed personal/capture"); return
    }

    // Capture to the seeded destination. Must succeed (not refused).
    let captureArgs = JSONValue.object([
        "requestID": .string("A4C22000-0000-0000-0000-000000000001"),
        "subject": .string("Default inbox capture test"),
        "content": .string("Capturing to the seeded default destination."),
        "destinationID": .string("personal/capture"),
        "sensitivity": .string("restricted"),
        "exportEligible": .bool(false),
        "lanEligible": .bool(false),
    ])
    let sc = await callTool(dispatcher, name: "moot_community_capture", arguments: captureArgs)
    let sc_ = try #require(sc)

    guard case .string(let outcome) = sc_["outcome"] else {
        Issue.record("A4-C22: capture outcome missing"); return
    }
    #expect(outcome == "applied",
            "A4-C22: capture to seeded default destination must be applied, got '\(outcome)'")

    guard case .string(let recordIDStr) = sc_["recordID"],
          UUID(uuidString: recordIDStr) != nil
    else {
        Issue.record("A4-C22: applied capture missing or invalid recordID"); return
    }

    // Downstream check: 2 drawers in personal/capture (1 sentinel + 1 user capture).
    let drawerCount = try await countDrawers(in: scratch.estateURL, wing: "personal", room: "capture")
    #expect(drawerCount == 2,
            "A4-C22: expected 1 sentinel + 1 user drawer in personal/capture, got \(drawerCount)")
}

@Test("A4-C23: existing non-empty estate behavior unchanged — no spurious seeding")
func noSpuriousSeedingOnNonEmptyEstate() async throws {
    let scratch = try CaptureScratch()
    defer { scratch.remove() }
    // Use seedEstateRooms to create personal/capture AND work/inbox (2 rooms).
    try await seedEstateRooms(at: scratch.estateURL)

    let (dispatcher, _) = makeDispatcher(layoutURL: scratch.layoutURL)
    let sc = await callTool(dispatcher, name: "moot_community_capture_choices")
    let sc_ = try #require(sc)

    guard case .array(let destinations) = sc_["destinations"] else {
        Issue.record("A4-C23: destinations not an array"); return
    }

    // Non-empty estate: no seeding must occur. Still exactly 2 destinations.
    #expect(destinations.count == 2,
            "A4-C23: non-empty estate must retain exactly 2 destinations, got \(destinations.count)")

    // personal/capture room must have exactly 1 drawer (the seed, no sentinel).
    let capDrawers = try await countDrawers(in: scratch.estateURL, wing: "personal", room: "capture")
    #expect(capDrawers == 1,
            "A4-C23: personal/capture must have exactly 1 seeded drawer (no sentinel), got \(capDrawers)")

    // work/inbox must also be unchanged.
    let inboxDrawers = try await countDrawers(in: scratch.estateURL, wing: "work", room: "inbox")
    #expect(inboxDrawers == 1,
            "A4-C23: work/inbox must have exactly 1 seeded drawer, got \(inboxDrawers)")
}
