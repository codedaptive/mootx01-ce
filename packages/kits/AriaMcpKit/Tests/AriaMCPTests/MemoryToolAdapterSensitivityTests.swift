// MemoryToolAdapterSensitivityTests.swift
//
// The `memory` tool's sensitivity gate: the adapter is a bulk,
// path-addressed surface with no grant ceremony, so it must match
// BitmapEvaluator's default no-claims recall posture — Normal-tier
// drawers (adjective sensitivity normal/elevated) are visible, restricted
// and secret drawers neither list nor resolve. Edits must carry the source
// drawer's tier forward (a re-capture hardcoding .normal would DOWNGRADE
// elevated drawers).

import Testing
import Foundation
import GeniusLocusKit
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import ServingLib
@testable import AriaMCP

// Pin fixture filing independently of wall-clock dispatch and trace reads.
private let fixtureCaptureInstant = Date(timeIntervalSince1970: 1_700_000_000)

@Suite("Anthropic memory tool sensitivity gate", .serialized)
struct MemoryToolAdapterSensitivityTests {
    private func makeHarness() async throws -> (GeniusLocusKit, EstateHandle, ToolDispatcher) {
        // The memory tool is opt-in; enable it for these dispatch-behavior
        // tests through the dispatcher's injected environment. Never setenv:
        // the process environment is shared with concurrently running suites
        // (the tool-count contract gates), so a process-global toggle races them.
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "memory-tool-sensitivity-tests")
        let storage = InMemoryStorage(
            configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory)
        )
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: fixtureCaptureInstant)
        let handle = try await kit.open(
            storage: storage, owner: owner, identityKeyStore: InMemoryEstateIdentityKeyStore(),
            now: fixtureCaptureInstant)
        return (kit, handle, ToolDispatcher(kit: kit, handle: handle,
                                            environment: ["MOOTX01_MEMORY_TOOL": "1"]))
    }

    @discardableResult
    private func seed(
        _ content: String,
        path: String,
        sensitivity: AdjectiveSensitivity,
        kit: GeniusLocusKit,
        handle: EstateHandle
    ) async throws -> Drawer {
        let room = String(path.dropFirst("/memories/".count))
        let frame = CaptureFrame(
            content: content,
            channel: .actuator,
            room: room,
            latticeAnchor: .udc("000"),
            addedBy: "aria-mcp-tests",
            embeddingModelID: "test-model-v1",
            sensitivity: sensitivity,
            provenanceChannel: .mcpAgent,
            sourceType: .imported,
            wing: "memories"
        )
        return try await kit.capture(handle, frame, mode: .regular, now: fixtureCaptureInstant)
    }

    private func text(of result: JSONValue) -> String {
        result.objectValue?["content"]?.arrayValue?
            .first?.objectValue?["text"]?.stringValue ?? ""
    }

    @Test("memory view excludes restricted and secret drawers")
    func viewExcludesRestrictedAndSecretDrawers() async throws {
        let (kit, handle, dispatcher) = try await makeHarness()
        try await seed("visible normal", path: "/memories/normal.txt", sensitivity: .normal, kit: kit, handle: handle)
        try await seed("visible elevated", path: "/memories/elevated.txt", sensitivity: .elevated, kit: kit, handle: handle)
        try await seed("private restricted secret-value", path: "/memories/private.txt", sensitivity: .restricted, kit: kit, handle: handle)
        try await seed("top secret secret-value", path: "/memories/secret.txt", sensitivity: .secret, kit: kit, handle: handle)

        let listing = text(of: try await dispatcher.dispatch(
            name: "memory",
            arguments: .object(["command": .string("view"), "path": .string("/memories")])
        ))
        #expect(listing.contains("/memories/normal.txt"))
        #expect(listing.contains("/memories/elevated.txt"),
                "elevated is Normal-tier and must stay visible (no-claims ceiling)")
        #expect(!listing.contains("/memories/private.txt"))
        #expect(!listing.contains("/memories/secret.txt"))

        let restrictedView = text(of: try await dispatcher.dispatch(
            name: "memory",
            arguments: .object(["command": .string("view"), "path": .string("/memories/private.txt")])
        ))
        #expect(restrictedView.contains("does not exist"))
        #expect(!restrictedView.contains("private restricted secret-value"))
    }

    @Test("memory edits preserve elevated sensitivity")
    func editsPreserveElevatedSensitivity() async throws {
        let (kit, handle, dispatcher) = try await makeHarness()
        try await seed("elevated old text", path: "/memories/elevated.txt", sensitivity: .elevated, kit: kit, handle: handle)

        let edit = text(of: try await dispatcher.dispatch(
            name: "memory",
            arguments: .object([
                "command": .string("str_replace"),
                "path": .string("/memories/elevated.txt"),
                "old_str": .string("old"),
                "new_str": .string("new"),
            ])
        ))
        #expect(edit.contains("edited"))

        let drawers = try await kit.allDrawers(
            in: handle, hydrationLevel: .full, limit: nil)
        let active = drawers.first { $0.content == "elevated new text" && $0.tombstonedAt == nil }
        #expect(active?.adjectiveSensitivity == .elevated,
                "str_replace re-capture must carry the source tier, not downgrade to .normal")
    }

    /// The memory tool is opt-in. With the flag disabled, a hard-coded tools/call
    /// to `memory` must be REFUSED at dispatch, not merely hidden from tools/list,
    /// like the vault disabled-refusal.
    @Test("disabled memory tool refuses dispatch")
    func disabledMemoryToolRefusesDispatch() async throws {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "memory-tool-disabled-test")
        let storage = InMemoryStorage(
            configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: fixtureCaptureInstant)
        let handle = try await kit.open(
            storage: storage, owner: owner, identityKeyStore: InMemoryEstateIdentityKeyStore(),
            now: fixtureCaptureInstant)
        let dispatcher = ToolDispatcher(kit: kit, handle: handle,
                                        environment: ["MOOTX01_MEMORY_TOOL": "0"])

        let result = text(of: try await dispatcher.dispatch(
            name: "memory",
            arguments: .object(["command": .string("view"), "path": .string("/memories")])))
        #expect(result.contains("disabled"),
                "a disabled memory tool must refuse a direct tools/call")
    }
}
