// MemoryGetTests+Support.swift: the estate, seeding and result helpers the
// moot_memory_get pieces share.

import Testing
import Foundation
import GeniusLocusKit
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import ServingLib
@testable import AriaMCP

extension MemoryGetTests {

    // Pin fixture filing independently of wall-clock dispatch and trace reads.
    static let fixtureCaptureInstant = Date(timeIntervalSince1970: 1_700_000_000)

    // MARK: - Harness

    func openEstate(
        in kit: GeniusLocusKit,
        owner: OwnerCredentials
    ) async throws -> EstateHandle {
        let storage = InMemoryStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .inMemory
        ))
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: Self.fixtureCaptureInstant)
        return try await kit.open(
            storage: storage, owner: owner, identityKeyStore: InMemoryEstateIdentityKeyStore(),
            now: Self.fixtureCaptureInstant)
    }

    /// Seed content directly into an estate via `kit.capture`, with full
    /// control over the adjective axes the containment gate reads.
    @discardableResult
    func seed(
        _ content: String,
        room: String = "mg-tests",
        sensitivity: AdjectiveSensitivity = .normal,
        in handle: EstateHandle,
        kit: GeniusLocusKit
    ) async throws -> Drawer {
        let frame = CaptureFrame(
            content: content,
            channel: .typed,
            room: room,
            latticeAnchor: .udc("004"),
            addedBy: "aria-mcp-tests",
            embeddingModelID: "test-model-v1",
            sensitivity: sensitivity
        )
        return try await kit.capture(handle, frame, now: Self.fixtureCaptureInstant)
    }

    /// Seed content with a chosen PROVENANCE sensitivity (bits 30-35,
    /// `Drawer.sensitivity`) — a different axis from the adjective sensitivity
    /// the `seed` helper above sets. The adjective axis stays `.normal` so the
    /// RecallFrame chain admits the row and it reaches the provenance gate,
    /// which is the boundary under test. Mirrors `SearchRedactionTests.seed`.
    @discardableResult
    func seedProvenance(
        _ content: String,
        room: String = "mg-tests",
        provenanceSensitivity: LocusKit.Sensitivity,
        in handle: EstateHandle,
        kit: GeniusLocusKit
    ) async throws -> Drawer {
        let frame = CaptureFrame(
            content: content,
            channel: .typed,
            room: room,
            latticeAnchor: .udc("004"),
            addedBy: "aria-mcp-tests",
            embeddingModelID: "test-model-v1",
            provenanceSensitivity: provenanceSensitivity
        )
        return try await kit.capture(handle, frame, now: Self.fixtureCaptureInstant)
    }

    /// Build v2 arguments for moot_memory_get.
    /// Arg names: memory_id, estate_id.
    func getArgs(id: String, estateID: UUID? = nil) -> JSONValue {
        var args: [String: JSONValue] = ["memory_id": .string(id)]
        if let estateID { args["estate_id"] = .string(estateID.uuidString) }
        return .object(args)
    }

    func text(of result: JSONValue) -> String? {
        result.objectValue?["content"]?.arrayValue?
            .first?.objectValue?["text"]?.stringValue
    }

    func isError(_ result: JSONValue) -> Bool {
        result.objectValue?["isError"]?.boolValue ?? false
    }
}
