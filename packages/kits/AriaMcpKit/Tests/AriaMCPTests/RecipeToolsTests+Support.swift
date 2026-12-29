// RecipeToolsTests+Support.swift: the shared harness for the recipe tools suite (estate, filing arguments, v2 payload readers, the fixture capture instant).

import Testing
import Foundation
import GeniusLocusKit
import GeniusLocusKitSchemaMigrations
import LocusKit
import CorpusKit
import SynapseKit
import NeuronKit
import CognitionKit
import PersistenceKit
import PersistenceKitInMemory
import ServingLib
@testable import AriaMCP

extension RecipeToolsTests {

    // Pin fixture filing independently of wall-clock dispatch and trace reads.
    static let fixtureCaptureInstant = Date(timeIntervalSince1970: 1_700_000_000)

    func openEstate(
        in kit: GeniusLocusKit, owner: OwnerCredentials
    ) async throws -> EstateHandle {
        let storage = InMemoryStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .inMemory))
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: Self.fixtureCaptureInstant)
        return try await kit.open(
            storage: storage, owner: owner, identityKeyStore: InMemoryEstateIdentityKeyStore(),
            now: Self.fixtureCaptureInstant)
    }

    func fileArgs(content: String) -> JSONValue {
        .object([
            "content": .string(content),
            "subject": .string(String(content.prefix(120))),
            "location": .string("recipe-tests"),
        ])
    }

    /// Access the typed payload from a v2 envelope result.
    /// content[0].text → compactText; structuredContent.data → typed payload.
    func structuredData(_ result: JSONValue) -> [String: JSONValue]? {
        result.objectValue?["structuredContent"]?.objectValue?["data"]?.objectValue
    }

    /// Extract memory IDs from a v2 recall result's structuredContent.data.results array.
    /// Normalises to lowercase so comparisons against canonicalUUID() outputs (which are
    /// lowercase) round-trip correctly — UUID.uuidString returns UPPERCASE in Swift.
    func resultIDs(_ result: JSONValue) -> [String] {
        structuredData(result)?["results"]?.arrayValue?
            .compactMap { $0.objectValue?["id"]?.stringValue?.lowercased() } ?? []
    }
}
