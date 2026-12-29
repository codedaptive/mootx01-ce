// CommunityCaptureTests+Refusals.swift
//
// Capture endpoint tests: stale destinations, privacy escalations and empty content are refused.
//
// Tests the two capture tools registered through CommunityContractDispatch
// against a real on-disk estate in a per-test temp directory; the shared setup is
// in CommunityCaptureTestsSupport.swift.

import Testing
import AriaMCP
import ServingLib

// MARK: - validation refusals

@Test("A4-C7: stale destination → refused(destination, destination-stale)")
func captureStaleDestinationRefused() async throws {
    let scratch = try CaptureScratch()
    defer { scratch.remove() }
    try await seedEstateRooms(at: scratch.estateURL)

    let (dispatcher, _) = makeDispatcher(layoutURL: scratch.layoutURL)

    let args = JSONValue.object([
        "requestID": .string("30000000-0000-0000-0000-000000000003"),
        "subject": .string("Stale destination test"),
        "content": .string("Keep this draft for correction."),
        "destinationID": .string("removed/inbox"),  // non-existent destination
        "sensitivity": .string("normal"),
        "exportEligible": .bool(false),
        "lanEligible": .bool(false),
    ])
    let sc = await callTool(dispatcher, name: "moot_community_capture", arguments: args)
    let sc_ = try #require(sc)

    guard case .string(let outcome) = sc_["outcome"] else {
        Issue.record("outcome missing")
        return
    }
    #expect(outcome == "refused", "expected refused for stale destination")
    guard case .string(let field) = sc_["field"] else {
        Issue.record("field missing")
        return
    }
    #expect(field == "destination")
    guard case .string(let reason) = sc_["reason"] else {
        Issue.record("reason missing")
        return
    }
    #expect(reason == "destination-stale", "expected destination-stale, got \(reason)")
}

@Test("A4-C9: lanEligible=true with exportEligible=false → refused(lan-eligibility, privacy-escalation)")
func captureLanWithoutExportRefused() async throws {
    let scratch = try CaptureScratch()
    defer { scratch.remove() }
    try await seedEstateRooms(at: scratch.estateURL)

    let (dispatcher, _) = makeDispatcher(layoutURL: scratch.layoutURL)

    // Matches fixture case "capture-lan-privacy-escalation-refused".
    let args = JSONValue.object([
        "requestID": .string("30000000-0000-0000-0000-000000000004"),
        "subject": .string("Secret"),
        "content": .string("Never leave the machine."),
        "destinationID": .string("personal/capture"),
        "sensitivity": .string("secret"),
        "exportEligible": .bool(false),
        "lanEligible": .bool(true),
    ])
    let sc = await callTool(dispatcher, name: "moot_community_capture", arguments: args)
    let sc_ = try #require(sc)

    guard case .string(let outcome) = sc_["outcome"] else {
        Issue.record("outcome missing"); return
    }
    #expect(outcome == "refused")
    guard case .string(let field) = sc_["field"] else {
        Issue.record("field missing"); return
    }
    #expect(field == "lan-eligibility")
    guard case .string(let reason) = sc_["reason"] else {
        Issue.record("reason missing"); return
    }
    #expect(reason == "privacy-escalation")
}

@Test("A4-C16: empty content → refused(content, capture-content-invalid)")
func captureEmptyContentRefused() async throws {
    let scratch = try CaptureScratch()
    defer { scratch.remove() }
    try await seedEstateRooms(at: scratch.estateURL)

    let (dispatcher, _) = makeDispatcher(layoutURL: scratch.layoutURL)

    let args = JSONValue.object([
        "requestID": .string("30000000-0000-0000-0000-000000000020"),
        "subject": .string("Empty content"),
        "content": .string(""),   // empty — must be refused
        "destinationID": .string("personal/capture"),
        "sensitivity": .string("normal"),
        "exportEligible": .bool(false),
        "lanEligible": .bool(false),
    ])
    let sc = await callTool(dispatcher, name: "moot_community_capture", arguments: args)
    let sc_ = try #require(sc)
    guard case .string(let outcome) = sc_["outcome"] else {
        Issue.record("outcome missing"); return
    }
    #expect(outcome == "refused")
    guard case .string(let field) = sc_["field"] else {
        Issue.record("field missing"); return
    }
    #expect(field == "content")
}

@Test("A4-C17: secret sensitivity with exportEligible=true → refused (privacy-escalation)")
func captureSecretWithExportRefused() async throws {
    let scratch = try CaptureScratch()
    defer { scratch.remove() }
    try await seedEstateRooms(at: scratch.estateURL)

    let (dispatcher, _) = makeDispatcher(layoutURL: scratch.layoutURL)

    let args = JSONValue.object([
        "requestID": .string("30000000-0000-0000-0000-000000000021"),
        "subject": .string("Secret export attempt"),
        "content": .string("Attempting to export a secret record."),
        "destinationID": .string("personal/capture"),
        "sensitivity": .string("secret"),
        "exportEligible": .bool(true),  // invalid: secret + exportEligible
        "lanEligible": .bool(false),
    ])
    let sc = await callTool(dispatcher, name: "moot_community_capture", arguments: args)
    let sc_ = try #require(sc)
    guard case .string(let outcome) = sc_["outcome"] else {
        Issue.record("outcome missing"); return
    }
    #expect(outcome == "refused")
    guard case .string(let field) = sc_["field"] else {
        Issue.record("field missing"); return
    }
    #expect(field == "export-eligibility")
    guard case .string(let reason) = sc_["reason"] else {
        Issue.record("reason missing"); return
    }
    #expect(reason == "privacy-escalation")
}
