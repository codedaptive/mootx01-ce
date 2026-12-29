// MemoryToolAdapterDefectsTests+EstateRouting.swift
//
// estateID routing and check order: a foreign estateID is refused with the resolver's error
// object, and the path guard and type checks answer before the estate.

import Testing
import Foundation
import GeniusLocusKit
import GeniusLocusKitSchemaMigrations
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import ServingLib
@testable import AriaMCP

extension MemoryToolAdapterDefectsTests {

    // MARK: - estateID and check order

    @Test("a random estateID is refused with the resolver's error object, and nothing is written")
    func foreignEstateIdIsRefusedAndNothingWritten() async throws {
        let (kit, handle, dispatcher) = try await makeHarness()
        let raw = UUID().uuidString
        let outcome = try await callOutcome(dispatcher, [
            "command": .string("create"),
            "path": .string("/memories/f.txt"),
            "file_text": .string("foreign"),
            "estateID": .string(raw),
        ])
        // The resolver's own error, passed through unchanged: no data.
        expectJSONRPCError(outcome, JSONRPCError(
            code: JSONRPCErrorCode.invalidParams, message: "Unknown estateID: \(raw)", data: nil))
        try await expectLiveContents(kit, handle, path: "/memories/f.txt", [])

        // A second, real estate: direct routing refuses it with the resolver's other text.
        let owner = OwnerCredentials(ownerIdentifier: "memory-tool-defects-tests")
        let otherStorage = InMemoryStorage(
            configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        _ = try await LocusKit.Estate.create(storage: otherStorage, owner: owner, now: Self.fixtureCaptureInstant)
        let other = try await kit.open(
            storage: otherStorage, owner: owner, identityKeyStore: InMemoryEstateIdentityKeyStore(),
            now: Self.fixtureCaptureInstant)
        let routed = dispatcher.registering(other)
        let otherBefore = try await drawerIDs(kit, other)
        let second = try await callOutcome(routed, [
            "command": .string("create"),
            "path": .string("/memories/g.txt"),
            "file_text": .string("second"),
            "estateID": .string(other.estateUUID.uuidString),
        ])
        expectJSONRPCError(second, JSONRPCError(
            code: JSONRPCErrorCode.invalidParams,
            message: "Direct estateID routing is limited to the default estate; "
                + "use moot_federated_recall for grant-authorized cross-estate reads.",
            data: nil))
        try await expectDrawerSetUnchanged(kit, other, before: otherBefore)
        try await expectLiveContents(kit, handle, path: "/memories/g.txt", [])
    }

    /// The names `tools/list` advertises for `tooling`, read through the JSON-RPC router the
    /// way a client reads them: the same `ARIA_MCPDispatcher` shape the other tests use.
    private func toolCatalogNames(_ tooling: ToolDispatcher) async throws -> [String] {
        let server = ARIA_MCPDispatcher(
            info: .init(name: "memory-tool-defects-tests", version: "test"), tooling: tooling)
        let response = try #require(await server.handle(
            JSONRPCRequest(id: .integer(1), method: "tools/list", params: nil)))
        guard case .result(let result) = response.payload else {
            Issue.record("tools/list did not return a result")
            return []
        }
        return result.objectValue?["tools"]?.arrayValue?.compactMap {
            $0.objectValue?["name"]?.stringValue
        } ?? []
    }

    @Test("a direct-routing refusal names a tool that tools/list advertises")
    func directRoutingRefusalNamesACatalogTool() async throws {
        let (kit, _, dispatcher) = try await makeHarness()
        let owner = OwnerCredentials(ownerIdentifier: "memory-tool-defects-tests")
        let otherStorage = InMemoryStorage(
            configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        _ = try await LocusKit.Estate.create(storage: otherStorage, owner: owner, now: Self.fixtureCaptureInstant)
        let other = try await kit.open(
            storage: otherStorage, owner: owner, identityKeyStore: InMemoryEstateIdentityKeyStore(),
            now: Self.fixtureCaptureInstant)
        let routed = dispatcher.registering(other)
        let outcome = try await callOutcome(routed, [
            "command": .string("create"),
            "path": .string("/memories/r.txt"),
            "file_text": .string("routed"),
            "estateID": .string(other.estateUUID.uuidString),
        ])
        guard case .refused(let error) = outcome else {
            Issue.record("a foreign estateID must be refused with -32602; got a reply")
            return
        }
        #expect(error.code == JSONRPCErrorCode.invalidParams, "got code \(error.code)")
        let named = try #require(
            error.message.firstMatch(of: /use (moot_[a-z_]+)/)?.output.1,
            "the refusal must name a tool after \"use\"; got: \(error.message)")
        let catalog = try await toolCatalogNames(routed)
        #expect(catalog.contains(String(named)),
                "the refusal names \(named), which tools/list does not advertise; tools/list has \(catalog.count) tools")
    }

    @Test("a bad path with a random estateID answers the path guard, not the estate")
    func badPathWithForeignEstateIdAnswersPathGuard() async throws {
        let (kit, handle, dispatcher) = try await makeHarness()
        let before = try await drawerIDs(kit, handle)
        let outcome = try await callOutcome(dispatcher, [
            "command": .string("create"),
            "path": .string("/etc/x"),
            "file_text": .string("x"),
            "estateID": .string(UUID().uuidString),
        ])
        expectJSONRPCError(outcome, Self.invalidArgument("Path must start with /memories: /etc/x", key: "path"))
        try await expectDrawerSetUnchanged(kit, handle, before: before)
    }

    @Test("a wrong-typed file_text with a random estateID answers the type check, not the estate")
    func wrongTypedFileTextWithForeignEstateIdAnswersTypeCheck() async throws {
        let (kit, handle, dispatcher) = try await makeHarness()
        let outcome = try await callOutcome(dispatcher, [
            "command": .string("create"),
            "path": .string("/memories/w.txt"),
            "file_text": .integer(7),
            "estateID": .string(UUID().uuidString),
        ])
        expectJSONRPCError(outcome, Self.invalidArgument(
            "Argument 'file_text' must be a string.", key: "file_text",
            correction: "Provide file_text as a string."))
        try await expectLiveContents(kit, handle, path: "/memories/w.txt", [])
    }

    @Test("rename checks old_path before new_path, so a bad source answers first")
    func renameGuardsOldPathBeforeNewPath() async throws {
        let (kit, handle, dispatcher) = try await makeHarness()
        let before = try await drawerIDs(kit, handle)
        let outcome = try await callOutcome(dispatcher, [
            "command": .string("rename"),
            "old_path": .string("/etc/a"),
            "new_path": .string("/memories/../b"),
        ])
        expectJSONRPCError(outcome, Self.invalidArgument("Path must start with /memories: /etc/a", key: "old_path"))
        try await expectDrawerSetUnchanged(kit, handle, before: before)
    }
}
