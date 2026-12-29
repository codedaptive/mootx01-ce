// FdcReclassifyTests+Support.swift: the shared harness for the moot_reclassify_fdc suite (estate, capture, envelope readers, floor reads).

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

extension FdcReclassifyTests {
    func makeDispatcher() async throws -> (GeniusLocusKit, EstateHandle, ToolDispatcher) {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "fdc-reclassify-tests")
        let storage = InMemoryStorage(
            configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory)
        )
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: fixtureCaptureInstant)
        let handle = try await kit.open(
            storage: storage, owner: owner, identityKeyStore: InMemoryEstateIdentityKeyStore(),
            now: fixtureCaptureInstant)
        return (kit, handle, ToolDispatcher(kit: kit, handle: handle, serverIdentity: "fdc-test"))
    }

    @discardableResult
    func capture(
        _ kit: GeniusLocusKit,
        _ handle: EstateHandle,
        content: String,
        code: String,
        qid: String? = nil,
        facets: String? = nil,
        secondaryQIDs: String? = nil,
        kind: ContentKind = .prose
    ) async throws -> String {
        let frame = CaptureFrame(
            content: content,
            channel: .typed,
            room: "fdc-reclassify",
            latticeAnchor: LatticeAnchor(
                udcCode: code,
                udcFacets: facets,
                wikidataQID: qid,
                wikidataQidsSecondary: secondaryQIDs),
            addedBy: "fdc-reclassify-tests",
            embeddingModelID: "test-model-v1",
            kind: kind)
        return try await kit.capture(handle, frame, now: fixtureCaptureInstant).id
    }

    // Extract the structured data object from a v2 envelope response.
    // Assertions on moot_reclassify_fdc must use this rather than the
    // text block: content[0].text is capped at 512 Unicode scalars by
    // AriaV2Envelope.compactText(), and the reclassify report exceeds
    // that cap as soon as the change list has any entries.
    func data(_ result: JSONValue) throws -> [String: JSONValue] {
        let obj = try #require(result.objectValue)
        #expect(obj["isError"]?.boolValue == false)
        return try #require(obj["structuredContent"]?.objectValue?["data"]?.objectValue)
    }

    func storedCode(_ kit: GeniusLocusKit, _ handle: EstateHandle, id: String) async throws -> String {
        let drawer = try #require((try await kit.allDrawers(in: handle)).first { $0.id == id })
        return drawer.udcCode
    }

    func storedDrawer(_ kit: GeniusLocusKit, _ handle: EstateHandle, id: String) async throws -> Drawer {
        try #require((try await kit.allDrawers(in: handle)).first { $0.id == id })
    }

    func fdcFloor(_ kit: GeniusLocusKit, _ handle: EstateHandle) async throws -> String? {
        try await kit.meta(in: handle, key: Self.fdcFloorKey)
    }

    // Extract content[0].text from a v2 envelope response for compact-text
    // assertions. The 512-scalar truncation is applied by AriaV2Envelope;
    // only assert on the prefix and on short substrings near the start.
    func compactText(_ result: JSONValue) -> String {
        result.objectValue?["content"]?.arrayValue?.first?.objectValue?["text"]?.stringValue ?? ""
    }
}
