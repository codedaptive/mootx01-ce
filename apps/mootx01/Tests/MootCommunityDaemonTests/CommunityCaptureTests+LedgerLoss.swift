// CommunityCaptureTests+LedgerLoss.swift
//
// Capture endpoint tests: retries after ledger loss and choices on an absent estate.
//
// Tests the two capture tools registered through CommunityContractDispatch
// against a real on-disk estate in a per-test temp directory; the shared setup is
// in CommunityCaptureTestsSupport.swift.

import Testing
import Foundation
import AriaMCP
import ServingLib

// MARK: - Ledger-loss retry does not create a duplicate drawer

/// Simulates the crash window: estate.capture succeeds but the ledger
/// write is never reached (crash between the two writes). On retry, the
/// coordinator must recover by querying the estate for the existing drawer via
/// the addedBy marker (moot_community_capture/<requestKey>) and MUST NOT write
/// a second drawer.
@Test("F10: ledger-loss retry does not create a duplicate drawer in the estate")
func ledgerLossRetryNoDuplicate() async throws {
    let scratch = try CaptureScratch()
    defer { scratch.remove() }
    try await seedEstateRooms(at: scratch.estateURL)

    let requestID = "F10A0000-0000-0000-0000-000000000001"
    let args = JSONValue.object([
        "requestID": .string(requestID),
        "subject": .string("Ledger loss recovery subject"),
        "content": .string("Content captured before simulated crash."),
        "destinationID": .string("personal/capture"),
        "sensitivity": .string("normal"),
        "exportEligible": .bool(false),
        "lanEligible": .bool(false),
    ])

    // First capture: succeeds and writes the ledger.
    let (dispatcher1, _) = makeDispatcher(layoutURL: scratch.layoutURL)
    let sc1 = await callTool(dispatcher1, name: "moot_community_capture", arguments: args)
    guard case .string(let outcome1) = sc1?["outcome"], outcome1 == "applied",
          case .string(let recordID1) = sc1?["recordID"] else {
        Issue.record("first capture failed: \(String(describing: sc1))"); return
    }

    // Simulate ledger loss: delete capture-ledger.json.
    let ledgerURL = scratch.layoutURL.appendingPathComponent("capture-ledger.json")
    try? FileManager.default.removeItem(at: ledgerURL)
    #expect(!FileManager.default.fileExists(atPath: ledgerURL.path),
            "ledger must be deleted before retry")

    // Retry: new coordinator instance over the same layout directory (no ledger on disk).
    // The coordinator must detect the missing ledger entry, query the estate for
    // an existing drawer with addedBy = "moot_community_capture/<requestKey>",
    // recover the receipt, and return "applied" — WITHOUT writing a second drawer.
    let (dispatcher2, _) = makeDispatcher(layoutURL: scratch.layoutURL)
    let sc2 = await callTool(dispatcher2, name: "moot_community_capture", arguments: args)
    guard case .string(let outcome2) = sc2?["outcome"], outcome2 == "applied",
          case .string(let recordID2) = sc2?["recordID"] else {
        Issue.record("retry after ledger loss failed: \(String(describing: sc2))"); return
    }

    // Recovery must produce the same recordID (same drawer, not a new one).
    #expect(recordID1 == recordID2,
            "retry after ledger loss must return the SAME recordID — no second drawer written")

    // The estate must still have exactly 2 drawers in personal/capture:
    // 1 seed drawer + 1 captured drawer (the retry must not add a third).
    let drawerCount = try await countDrawers(in: scratch.estateURL, wing: "personal", room: "capture")
    #expect(drawerCount == 2,
            "after ledger-loss retry, must have exactly 1 seed + 1 capture (no duplicate), got \(drawerCount)")
}

@Test("F10: ledger-loss recovery refuses changed destination or LAN policy")
func ledgerLossRecoveryRejectsChangedPolicy() async throws {
    let scratch = try CaptureScratch()
    defer { scratch.remove() }
    try await seedEstateRooms(at: scratch.estateURL)

    let requestID = "F10A0000-0000-0000-0000-000000000002"
    let original = JSONValue.object([
        "requestID": .string(requestID),
        "subject": .string("Recovery binding"),
        "content": .string("The committed drawer binds the full request policy."),
        "destinationID": .string("personal/capture"),
        "sensitivity": .string("normal"),
        "exportEligible": .bool(true),
        "lanEligible": .bool(false),
    ])
    let (firstDispatcher, _) = makeDispatcher(layoutURL: scratch.layoutURL)
    let first = await callTool(firstDispatcher, name: "moot_community_capture", arguments: original)
    #expect(first?["outcome"] == .string("applied"))

    try FileManager.default.removeItem(
        at: scratch.layoutURL.appendingPathComponent("capture-ledger.json")
    )

    let changed = JSONValue.object([
        "requestID": .string(requestID),
        "subject": .string("Recovery binding"),
        "content": .string("The committed drawer binds the full request policy."),
        "destinationID": .string("work/inbox"),
        "sensitivity": .string("normal"),
        "exportEligible": .bool(true),
        "lanEligible": .bool(true),
    ])
    let (secondDispatcher, _) = makeDispatcher(layoutURL: scratch.layoutURL)
    let retry = await callTool(secondDispatcher, name: "moot_community_capture", arguments: changed)
    #expect(retry?["outcome"] == .string("refused"))
    #expect(retry?["reason"] == .string("request-conflict"))

    let personalCount = try await countDrawers(
        in: scratch.estateURL, wing: "personal", room: "capture"
    )
    let workCount = try await countDrawers(
        in: scratch.estateURL, wing: "work", room: "inbox"
    )
    #expect(personalCount == 2)
    #expect(workCount == 1)
}

// MARK: - captureChoices fails closed when estate.sqlite is absent

/// When estate.sqlite does not exist, captureChoices must return an empty
/// destinations array — it must NOT create the estate file as a side effect.
/// This verifies the fail-closed gate on an absent estate.
@Test("F11: captureChoices returns empty destinations when estate.sqlite is absent")
func captureChoicesFailsClosedOnAbsentEstate() async throws {
    let scratch = try CaptureScratch()
    defer { scratch.remove() }
    // Deliberately do NOT call seedEstateRooms — estate.sqlite must not exist.
    #expect(!FileManager.default.fileExists(atPath: scratch.estateURL.path),
            "estate.sqlite must be absent at test start")

    let (dispatcher, _) = makeDispatcher(layoutURL: scratch.layoutURL)
    let sc = await callTool(dispatcher, name: "moot_community_capture_choices")
    let sc_ = try #require(sc, "captureChoices must return a response even with absent estate")

    // Must return empty destinations (fail-closed, not crash or auto-create).
    guard case .array(let destinations) = sc_["destinations"] else {
        Issue.record("F11: destinations field missing from captureChoices response"); return
    }
    #expect(destinations.isEmpty,
            "F11: captureChoices must return empty destinations when estate is absent, got \(destinations.count)")

    // estate.sqlite must NOT have been created as a side effect.
    #expect(!FileManager.default.fileExists(atPath: scratch.estateURL.path),
            "F11: captureChoices must NOT create estate.sqlite (fail-closed gate)")
}
