// SessionProtocolTests.swift
//
// Fixture parity checks for the session orientation texts:
// `AriaV2HelpService.globalModifiersHelpText` and `ToolDispatcher.modesStatusSection`
// must each be byte-identical to a Conformance fixture that both ports read.

import Testing
import Foundation
import GeniusLocusKit
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
@testable import AriaMCP
import AriaMCPTestSupport
import ServingLib

/// `.serialized`: every test opens a live in-memory estate and issues
/// real dispatch calls. Preserve sequential execution for isolation.
@Suite("Session protocol", .serialized)
struct SessionProtocolTests {

    // MARK: - Harness

    private func makeDispatcher(ownerID: String = "sp-tests") async throws -> ToolDispatcher {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: ownerID)
        let storage = InMemoryStorage(
            configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory)
        )
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: pinnedCaptureInstant)
        let handle = try await kit.open(
            storage: storage, owner: owner, identityKeyStore: InMemoryEstateIdentityKeyStore(),
            now: pinnedCaptureInstant)
        return ToolDispatcher(kit: kit, handle: handle)
    }

    private func text(of result: JSONValue) -> String {
        result.objectValue?["content"]?.arrayValue?
            .first?.objectValue?["text"]?.stringValue ?? ""
    }

    private func isErrorResult(_ result: JSONValue) -> Bool {
        result.objectValue?["isError"]?.boolValue ?? false
    }

    // MARK: - Byte-identity: globalModifiersHelpText (shared fixture with Rust)

    /// Gate: `AriaV2HelpService.globalModifiersHelpText` must be byte-identical to
    /// the Rust `GLOBAL_MODIFIERS_HELP_TEXT` constant via the shared fixture.
    ///
    /// Both ports read `Tests/Conformance/global_modifiers_help_fixture.json`.
    /// If either port's text diverges (changed grammar, different excluded-ops list,
    /// different Unicode escaping), this test catches it alongside the Rust equivalent.
    ///
    /// How it fails if reverted: any edit to `globalModifiersHelpText` without
    /// updating the fixture → assert fires; also fires if the port diverges from the
    /// fixture the Rust test passes, surfacing a parity break.
    @Test("globalModifiersHelpText is byte-identical to shared fixture (parity with Rust)")
    func globalModifiersHelpByteIdentity() throws {
        let fixtureURL = URL(fileURLWithPath: #filePath)
            .deletingLastPathComponent()  // …/AriaMCPTests
            .deletingLastPathComponent()  // …/Tests
            .appendingPathComponent("Conformance/global_modifiers_help_fixture.json")

        let data = try Data(contentsOf: fixtureURL)
        let json = try JSONSerialization.jsonObject(with: data) as? [String: Any]
        guard let expected = json?["expected"] as? String else {
            Issue.record("global_modifiers_help_fixture.json must have an \'expected\' string field")
            return
        }

        let actual = AriaV2HelpService.globalModifiersHelpText

        #expect(actual == expected,
                "globalModifiersHelpText must be byte-identical to shared fixture — \nActual length: \(actual.utf8.count)\nExpected length: \(expected.utf8.count)")
    }

    // MARK: - Byte-identity: modesStatusSection (shared fixture with Rust)

    /// Gate: `SessionProtocol.modesStatusSection` must produce the byte-identical
    /// string that Rust's `modes_status_section()` produces.
    ///
    /// Both ports read `Tests/Conformance/modes_status_section_fixture.json`.
    /// If either port's rendering diverges (different separator, wrong contract
    /// text, missing mode), this test catches it alongside the Rust equivalent.
    ///
    /// How it fails if reverted: any edit to `MootMode.contract`, `MootMode.rawValue`,
    /// or the surrounding template strings without updating the fixture → assert fires;
    /// also fires if this port's output diverges from the fixture the Rust test passes,
    /// surfacing a parity break.
    @Test("modesStatusSection is byte-identical to shared fixture (parity with Rust)")
    func modesStatusSectionByteIdentity() throws {
        let fixtureURL = URL(fileURLWithPath: #filePath)
            .deletingLastPathComponent()  // …/AriaMCPTests
            .deletingLastPathComponent()  // …/Tests
            .appendingPathComponent("Conformance/modes_status_section_fixture.json")

        let data = try Data(contentsOf: fixtureURL)
        let json = try JSONSerialization.jsonObject(with: data) as? [String: Any]
        guard let expected = json?["expected"] as? String else {
            Issue.record("modes_status_section_fixture.json must have an 'expected' string field")
            return
        }

        let actual = ToolDispatcher.modesStatusSection

        #expect(actual == expected,
                "modesStatusSection must be byte-identical to shared fixture — \nActual length: \(actual.utf8.count)\nExpected length: \(expected.utf8.count)")
    }

}

