// GateRejectionMessageTests+Support.swift: the in-memory estate fixture and the dispatch and assertion helpers the gate-rejection tests share.
import Testing
import Foundation
import GeniusLocusKit
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
@testable import AriaMCP
import AriaMCPTestSupport
import ServingLib

extension GateRejectionMessageTests {

    // MARK: - Estate fixture

    /// A fresh in-memory estate: the dispatcher, the kit and handle it wraps,
    /// and the storage behind them, for tests that write rows directly.
    func makeEstate() async throws -> (
        dispatcher: ToolDispatcher, kit: GeniusLocusKit, handle: EstateHandle, storage: InMemoryStorage
    ) {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "gate-rejection-tests")
        let storage = InMemoryStorage(
            configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory)
        )
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: pinnedCaptureInstant)
        let handle = try await kit.open(
            storage: storage, owner: owner, identityKeyStore: InMemoryEstateIdentityKeyStore(),
            now: pinnedCaptureInstant)
        return (ToolDispatcher(kit: kit, handle: handle), kit, handle, storage)
    }

    /// Build a ToolDispatcher wired to a fresh in-memory estate.
    func makeDispatcher() async throws -> ToolDispatcher {
        try await makeEstate().dispatcher
    }

    // MARK: - Helpers

    /// File a memory and return its drawer id.
    func fileActiveMemory(_ dispatcher: ToolDispatcher) async throws -> String {
        let result = try await dispatcher.dispatch(
            name: "moot_file_memory",
            arguments: .object([
                "content": .string("gate-rejection test fixture"),
                "subject": .string("gate-rejection test fixture"),
                "location": .string("General"),
            ])
        )
        let text = result.objectValue?["content"]?
            .arrayValue?.first?.objectValue?["text"]?.stringValue ?? ""
        let id = text.components(separatedBy: "\n").first?
            .replacingOccurrences(of: "filed memory ", with: "") ?? ""
        #expect(!id.isEmpty, "filed memory must return a non-empty id")
        return id
    }

    /// Apply a named mutation to the memory identified by `id`.
    /// v2 arg name: memory_id (not id).
    func updateMemory(
        _ dispatcher: ToolDispatcher,
        id: String,
        mutation: String
    ) async throws -> JSONValue {
        try await dispatcher.dispatch(
            name: "moot_update_memory",
            arguments: .object([
                "memory_id": .string(id),
                "mutation": .string(mutation),
            ])
        )
    }

    /// The `structuredContent.error.code` of a v2 refusal.
    func refusalCode(_ result: JSONValue) -> String? {
        result.objectValue?["structuredContent"]?.objectValue?["error"]?.objectValue?["code"]?.stringValue
    }

    /// Assert that `result` is a `gate_refused` tool-level error containing
    /// `expectedPhrase` and NOT containing any internal type names.
    func assertGateRejection(_ result: JSONValue, expectedPhrase: String) {
        // isError must be true.
        let isError = result.objectValue?["isError"]?.boolValue == true
        #expect(isError, "expected tool-level error; got: \(result)")
        #expect(refusalCode(result) == "gate_refused", "expected gate_refused; got: \(result)")

        let msg = result.objectValue?["content"]?
            .arrayValue?.first?.objectValue?["text"]?.stringValue ?? ""

        // No Swift type names.
        #expect(
            !msg.contains("basisViolation"),
            "error message must not contain 'basisViolation'; got: \(msg)"
        )
        #expect(
            !msg.contains("illegalTransition"),
            "error message must not contain 'illegalTransition'; got: \(msg)"
        )
        #expect(
            !msg.contains("GateViolation"),
            "error message must not contain 'GateViolation'; got: \(msg)"
        )
        #expect(
            !msg.contains("underlyingEstateFailure"),
            "error message must not contain 'underlyingEstateFailure'; got: \(msg)"
        )

        // Expected actionable phrase.
        #expect(
            msg.contains(expectedPhrase),
            "expected phrase '\(expectedPhrase)' in error message; got: \(msg)"
        )
    }
}
