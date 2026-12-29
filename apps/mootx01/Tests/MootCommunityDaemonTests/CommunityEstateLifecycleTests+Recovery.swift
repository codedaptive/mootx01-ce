// CommunityEstateLifecycleTests+Recovery.swift
// Estate-lifecycle recovery tests: corrupt estate, absent estate, recover without authority.
//
// Test coverage:
//   corrupt estate file → corrupt state with bounded diagnosis + choices
//   open of absent estateID → blocked{estate-missing}
//   recover without authority → blocked{authority-insufficient}

import Testing
import Foundation
@testable import AriaMCP

// MARK: - corrupt estate → corrupt state

@Test("A3-E5: corrupt estate file ⇒ corrupt state with bounded diagnosis + choices")
func corruptEstateReturnsCorruptState() async throws {
    let scratch = try LifecycleScratch()
    defer { scratch.remove() }

    // Write garbage bytes to the estate path. A real SQLite file starts with
    // "SQLite format 3\0"; these bytes are not that — LocusKit/SQLiteStorage
    // will refuse to open the file and throw a typed error.
    let garbage = Data(repeating: 0xDE, count: 4096)
    let estateURL = scratch.layoutURL.appendingPathComponent("estate.sqlite")
    try garbage.write(to: estateURL)

    let (dispatcher, _) = makeLifecycleDispatcher(layoutURL: scratch.layoutURL)
    let sc = await callTool(dispatcher, name: "moot_community_estate_inspect")
    #expect(stateString(sc) == "corrupt", "Garbage estate file must return corrupt state")

    // Verify the required fields are present and bounded.
    guard case .string(let diagnosis) = sc?["diagnosis"] else {
        Issue.record("A3-E5: corrupt state missing diagnosis")
        return
    }
    #expect(!diagnosis.isEmpty, "diagnosis must be non-empty")
    // Diagnosis must be bounded — never a raw SQL error (which may contain
    // SQL text or file-path fragments). We check it is one of our known prefixes.
    let knownDiagnosisPrefixes = [
        "The canonical store failed",
        "The estate encryption key",
        "The estate is locked",
        "The estate connection",
        "The WAL is non-empty",
        "An unexpected",
        "The estate storage backend",
    ]
    let diagnosisIsBounded = knownDiagnosisPrefixes.contains { diagnosis.hasPrefix($0) }
    #expect(diagnosisIsBounded, "diagnosis must be a bounded classification string, not raw error text: \(diagnosis)")

    // Choices must be a non-empty array.
    guard case .array(let choices) = sc?["choices"], !choices.isEmpty else {
        Issue.record("A3-E5: corrupt state missing choices array")
        return
    }
    // Each choice must have the required fields.
    for choice in choices {
        guard case .object(let c) = choice else { continue }
        #expect(c["id"] != nil, "choice must have id")
        #expect(c["title"] != nil, "choice must have title")
        #expect(c["consequence"] != nil, "choice must have consequence")
        #expect(c["isDestructive"] != nil, "choice must have isDestructive")
    }

    assertValidEstateLifecycleShape(sc, context: "A3-E5 corrupt")
}

// MARK: - open of absent estateID → estate-missing

@Test("A3-E6: open of absent estateID ⇒ blocked{estate-missing}")
func openAbsentEstateIDReturnsEstateMissing() async throws {
    let scratch = try LifecycleScratch()
    defer { scratch.remove() }
    let (dispatcher, _) = makeLifecycleDispatcher(layoutURL: scratch.layoutURL)

    // No estate file exists — requesting any UUID should return estate-missing.
    let absentID = UUID(uuidString: "DEAD0000-0000-0000-0000-000000000000")!
    let sc = await callTool(
        dispatcher, name: "moot_community_estate_open",
        arguments: .object(["estateID": .string(absentID.uuidString.lowercased())])
    )
    #expect(stateString(sc) == "blocked", "Opening absent estate must return blocked")
    guard case .string(let reason) = sc?["reason"] else {
        Issue.record("A3-E6: missing reason in blocked state")
        return
    }
    #expect(reason == "estate-missing", "blocked reason must be estate-missing, not \(reason)")
    assertValidEstateLifecycleShape(sc, context: "A3-E6 open-absent")
}

// MARK: - recover without authority → blocked

@Test("A3-E8: recover without authority ⇒ blocked{authority-insufficient}")
func recoverWithoutAuthorityIsRefused() async throws {
    let scratch = try LifecycleScratch()
    defer { scratch.remove() }
    let (dispatcher, _) = makeLifecycleDispatcher(layoutURL: scratch.layoutURL)

    // The community edition has no authority escalation; any recovery choice
    // must be refused (this matches fixture estate-recovery-refused-without-authority).
    let sc = await callTool(
        dispatcher, name: "moot_community_estate_recover",
        arguments: .object(["choiceID": .string("restore-last-good")])
    )
    #expect(stateString(sc) == "blocked", "recover without authority must return blocked")
    guard case .string(let reason) = sc?["reason"] else {
        Issue.record("A3-E8: missing reason in blocked state")
        return
    }
    #expect(reason == "authority-insufficient",
            "blocked reason must be authority-insufficient, not \(reason)")
    assertValidEstateLifecycleShape(sc, context: "A3-E8 recover-refused")
}
