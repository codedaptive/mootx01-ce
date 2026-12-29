// CommunityCaptureTests+Ledger.swift
//
// Capture endpoint tests: content-change conflicts and a capture ledger that holds no content verifier.
//
// Tests the two capture tools registered through CommunityContractDispatch
// against a real on-disk estate in a per-test temp directory; the shared setup is
// in CommunityCaptureTestsSupport.swift.

import Testing
import Foundation
import CryptoKit
import AriaMCP
import ServingLib

// MARK: - Content change on same requestID → request-conflict

/// Same requestID + different content (different SHA-256) must produce
/// "request-conflict" — not silently return the old receipt as if the
/// content were unchanged.
@Test("F5: same requestID with different content returns request-conflict")
func conflictOnContentChange() async throws {
    let scratch = try CaptureScratch()
    defer { scratch.remove() }
    try await seedEstateRooms(at: scratch.estateURL)

    let (dispatcher, _) = makeDispatcher(layoutURL: scratch.layoutURL)

    let requestID = "F5000000-0000-0000-0000-000000000001"

    // First capture: original content.
    let firstArgs = JSONValue.object([
        "requestID": .string(requestID),
        "subject": .string("Research notes"),
        "content": .string("Original content for F5 test."),
        "destinationID": .string("personal/capture"),
        "sensitivity": .string("normal"),
        "exportEligible": .bool(false),
        "lanEligible": .bool(false),
    ])
    let sc1 = await callTool(dispatcher, name: "moot_community_capture", arguments: firstArgs)
    guard case .string(let outcome1) = sc1?["outcome"], outcome1 == "applied" else {
        Issue.record("first capture must return applied, got: \(String(describing: sc1))"); return
    }

    // Second capture: same requestID, DIFFERENT content.
    // The content hash will differ → must return request-conflict, not the old receipt.
    let conflictArgs = JSONValue.object([
        "requestID": .string(requestID),
        "subject": .string("Research notes"),
        "content": .string("CHANGED content — different SHA-256 hash."),
        "destinationID": .string("personal/capture"),
        "sensitivity": .string("normal"),
        "exportEligible": .bool(false),
        "lanEligible": .bool(false),
    ])
    let sc2 = await callTool(dispatcher, name: "moot_community_capture", arguments: conflictArgs)
    guard case .string(let outcome2) = sc2?["outcome"] else {
        Issue.record("outcome missing in second capture response"); return
    }
    #expect(outcome2 == "refused",
            "same requestID with different content must return refused, got: \(outcome2)")
    guard case .string(let reason) = sc2?["reason"] else {
        Issue.record("reason missing in refused response"); return
    }
    #expect(reason == "request-conflict",
            "refused reason must be request-conflict, got: \(reason)")
}

@Test("capture ledger persists no plaintext content verifier")
func captureLedgerContainsNoContentOracle() async throws {
    let scratch = try CaptureScratch()
    defer { scratch.remove() }
    try await seedEstateRooms(at: scratch.estateURL)

    let (dispatcher, _) = makeDispatcher(layoutURL: scratch.layoutURL)
    let content = "low entropy secret phrase"
    let subject = "private subject"
    let args = JSONValue.object([
        "requestID": .string("F5000000-0000-0000-0000-000000000002"),
        "subject": .string(subject),
        "content": .string(content),
        "destinationID": .string("personal/capture"),
        "sensitivity": .string("secret"),
        "exportEligible": .bool(false),
        "lanEligible": .bool(false),
    ])
    let result = await callTool(dispatcher, name: "moot_community_capture", arguments: args)
    #expect(result?["outcome"] == .string("applied"))

    let ledger = try Data(contentsOf: scratch.layoutURL.appendingPathComponent("capture-ledger.json"))
    let ledgerText = String(decoding: ledger, as: UTF8.self)
    let digest = SHA256.hash(data: Data((content + "\0" + subject).utf8))
        .map { String(format: "%02x", $0) }.joined()
    #expect(!ledgerText.contains(content))
    #expect(!ledgerText.contains(subject))
    #expect(!ledgerText.contains(digest))
    #expect(!ledgerText.contains("\"contentHash\""))
}

@Test("legacy plaintext content verifier is scrubbed while exact retry remains valid")
func legacyCaptureLedgerVerifierIsScrubbed() async throws {
    let scratch = try CaptureScratch()
    defer { scratch.remove() }
    try await seedEstateRooms(at: scratch.estateURL)

    let requestID = "F5000000-0000-0000-0000-000000000003"
    let args = JSONValue.object([
        "requestID": .string(requestID),
        "subject": .string("legacy subject"),
        "content": .string("legacy content"),
        "destinationID": .string("personal/capture"),
        "sensitivity": .string("restricted"),
        "exportEligible": .bool(false),
        "lanEligible": .bool(false),
    ])
    let (firstDispatcher, _) = makeDispatcher(layoutURL: scratch.layoutURL)
    let first = await callTool(firstDispatcher, name: "moot_community_capture", arguments: args)
    guard case .string(let firstID) = first?["recordID"] else {
        Issue.record("first capture did not return a record ID")
        return
    }

    let ledgerURL = scratch.layoutURL.appendingPathComponent("capture-ledger.json")
    let data = try Data(contentsOf: ledgerURL)
    var root = try #require(try JSONSerialization.jsonObject(with: data) as? [String: Any])
    let key = requestID.lowercased()
    var entry = try #require(root[key] as? [String: Any])
    entry["contentHash"] = String(repeating: "a", count: 64)
    root[key] = entry
    try JSONSerialization.data(withJSONObject: root, options: [.sortedKeys]).write(to: ledgerURL)

    let (secondDispatcher, _) = makeDispatcher(layoutURL: scratch.layoutURL)
    let retry = await callTool(secondDispatcher, name: "moot_community_capture", arguments: args)
    #expect(retry?["outcome"] == .string("applied"))
    #expect(retry?["recordID"] == .string(firstID))

    let scrubbed = String(decoding: try Data(contentsOf: ledgerURL), as: UTF8.self)
    #expect(!scrubbed.contains("\"contentHash\""))
    #expect(!scrubbed.contains(String(repeating: "a", count: 64)))
}
