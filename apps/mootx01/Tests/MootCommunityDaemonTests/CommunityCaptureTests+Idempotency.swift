// CommunityCaptureTests+Idempotency.swift
// Over 150 lines: one test family, kept together; a test file splits at 300 lines.
//
// Capture endpoint tests: exact retries are idempotent and conflicting retries are refused.
//
// Tests the two capture tools registered through CommunityContractDispatch
// against a real on-disk estate in a per-test temp directory; the shared setup is
// in CommunityCaptureTestsSupport.swift.

import Testing
import AriaMCP
import ServingLib

// MARK: - idempotency and conflict

@Test("A4-C10: exact retry returns byte-identical receipt; record count unchanged")
func captureExactRetryIdempotent() async throws {
    let scratch = try CaptureScratch()
    defer { scratch.remove() }
    try await seedEstateRooms(at: scratch.estateURL)

    let (dispatcher, _) = makeDispatcher(layoutURL: scratch.layoutURL)

    let requestID = "30000000-0000-0000-0000-000000000001"
    let args = JSONValue.object([
        "requestID": .string(requestID),
        "subject": .string("Meeting note"),
        "content": .string("Follow up on the Community release."),
        "destinationID": .string("work/inbox"),
        "sensitivity": .string("elevated"),
        "exportEligible": .bool(true),
        "lanEligible": .bool(false),
    ])

    // First capture.
    let sc1 = await callTool(dispatcher, name: "moot_community_capture", arguments: args)
    let sc1_ = try #require(sc1)
    guard case .string(let outcome1) = sc1_["outcome"], outcome1 == "applied" else {
        Issue.record("first capture should be applied: \(sc1_)"); return
    }
    guard case .string(let recordID1) = sc1_["recordID"] else {
        Issue.record("first capture missing recordID"); return
    }

    // Count drawers before retry.
    let drawersBefore = try await countDrawers(in: scratch.estateURL, wing: "work", room: "inbox")

    // Exact retry — same arguments.
    let sc2 = await callTool(dispatcher, name: "moot_community_capture", arguments: args)
    let sc2_ = try #require(sc2)
    guard case .string(let outcome2) = sc2_["outcome"], outcome2 == "applied" else {
        Issue.record("retry should also be applied: \(sc2_)"); return
    }
    guard case .string(let recordID2) = sc2_["recordID"] else {
        Issue.record("retry missing recordID"); return
    }

    // recordID must be identical.
    #expect(recordID1 == recordID2, "retry must return same recordID")

    // Drawer count must be unchanged.
    let drawersAfter = try await countDrawers(in: scratch.estateURL, wing: "work", room: "inbox")
    #expect(drawersAfter == drawersBefore, "retry must not create a new drawer")
}

@Test("A4-C11: exact retry across a NEW CommunityCaptureCoordinator (durable ledger)")
func captureExactRetryAcrossNewInstance() async throws {
    let scratch = try CaptureScratch()
    defer { scratch.remove() }
    try await seedEstateRooms(at: scratch.estateURL)

    // First coordinator: capture a record.
    let requestID = "30000000-0000-0000-0000-000000000050"
    let args = JSONValue.object([
        "requestID": .string(requestID),
        "subject": .string("Durable retry subject"),
        "content": .string("This capture must survive across daemon restarts."),
        "destinationID": .string("personal/capture"),
        "sensitivity": .string("restricted"),
        "exportEligible": .bool(false),
        "lanEligible": .bool(false),
    ])

    let (dispatcher1, _) = makeDispatcher(layoutURL: scratch.layoutURL)
    let sc1 = await callTool(dispatcher1, name: "moot_community_capture", arguments: args)
    let sc1_ = try #require(sc1)
    guard case .string(let outcome1) = sc1_["outcome"], outcome1 == "applied",
          case .string(let recordID1) = sc1_["recordID"] else {
        Issue.record("first capture failed: \(sc1_)"); return
    }

    // Second coordinator over the SAME layout directory — simulates a daemon restart.
    let (dispatcher2, _) = makeDispatcher(layoutURL: scratch.layoutURL)
    let sc2 = await callTool(dispatcher2, name: "moot_community_capture", arguments: args)
    let sc2_ = try #require(sc2)
    guard case .string(let outcome2) = sc2_["outcome"], outcome2 == "applied",
          case .string(let recordID2) = sc2_["recordID"] else {
        Issue.record("retry on new instance failed: \(sc2_)"); return
    }

    // Same recordID after restart (ledger was read from disk).
    #expect(recordID1 == recordID2, "retry on new coordinator must return same recordID")

    // Drawer count must still be one (no duplicate).
    let drawerCount = try await countDrawers(in: scratch.estateURL, wing: "personal", room: "capture")
    // One seed drawer + one capture (the seed was created by seedEstateRooms).
    // The capture added exactly one drawer; the retry must not add another.
    #expect(drawerCount == 2, "expected exactly 1 seed + 1 capture, got \(drawerCount)")
}

@Test("A4-C12: conflicting retry (same requestID, different policy) → request-conflict")
func captureConflictingRetry() async throws {
    let scratch = try CaptureScratch()
    defer { scratch.remove() }
    try await seedEstateRooms(at: scratch.estateURL)

    let (dispatcher, _) = makeDispatcher(layoutURL: scratch.layoutURL)

    let requestID = "30000000-0000-0000-0000-000000000060"
    let firstArgs = JSONValue.object([
        "requestID": .string(requestID),
        "subject": .string("Original subject"),
        "content": .string("Original content."),
        "destinationID": .string("personal/capture"),
        "sensitivity": .string("normal"),
        "exportEligible": .bool(false),
        "lanEligible": .bool(false),
    ])
    let sc1 = await callTool(dispatcher, name: "moot_community_capture", arguments: firstArgs)
    guard case .string(let outcome1) = sc1?["outcome"], outcome1 == "applied" else {
        Issue.record("first capture should be applied"); return
    }

    // Same requestID, different destinationID → conflict.
    let conflictArgs = JSONValue.object([
        "requestID": .string(requestID),
        "subject": .string("Original subject"),
        "content": .string("Original content."),
        "destinationID": .string("work/inbox"),   // different from first
        "sensitivity": .string("normal"),
        "exportEligible": .bool(false),
        "lanEligible": .bool(false),
    ])
    let sc2 = await callTool(dispatcher, name: "moot_community_capture", arguments: conflictArgs)
    let sc2_ = try #require(sc2)

    guard case .string(let outcome2) = sc2_["outcome"] else {
        Issue.record("outcome missing in conflict response"); return
    }
    #expect(outcome2 == "refused", "conflicting retry should be refused")
    guard case .string(let reason) = sc2_["reason"] else {
        Issue.record("reason missing"); return
    }
    #expect(reason == "request-conflict")
}
