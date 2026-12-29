// SensitivityLinkReviewGateTests+Support.swift: the estate, drawer seeding and result
// helpers the link and review gate pieces share.

import Testing
import Foundation
import GeniusLocusKit
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import ServingLib
@testable import AriaMCP

extension SensitivityLinkReviewGateTests {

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

    /// Seed a drawer with the given sensitivity directly through the kit,
    /// bypassing the write-gate under test.
    @discardableResult
    func seedDrawer(
        _ content: String,
        sensitivity: AdjectiveSensitivity = .normal,
        in handle: EstateHandle,
        kit: GeniusLocusKit
    ) async throws -> Drawer {
        let frame = CaptureFrame(
            content: content,
            channel: .typed,
            room: "slrg-tests",
            latticeAnchor: .udc("slrg"),
            addedBy: "slrg-tests",
            embeddingModelID: "test-model-v1",
            sensitivity: sensitivity
        )
        return try await kit.capture(handle, frame, now: Self.fixtureCaptureInstant)
    }

    func errorObject(_ result: JSONValue) -> [String: JSONValue]? {
        result.objectValue?["structuredContent"]?.objectValue?["error"]?.objectValue
    }

    func isError(_ result: JSONValue) -> Bool {
        result.objectValue?["isError"]?.boolValue ?? false
    }
}
