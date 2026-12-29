// LensToolsTests+Support.swift: the shared estate harness and result readers for the Lens tools suite.

import Testing
import Foundation
import GeniusLocusKit
import LocusKit
import NeuronKit
import CognitionKit
import PersistenceKit
import PersistenceKitInMemory
import ServingLib
@testable import AriaMCP

// Pin fixture filing independently of wall-clock dispatch and trace reads.
private let fixtureCaptureInstant = Date(timeIntervalSince1970: 1_700_000_000)

extension LensToolsTests {

    func openEstate(
        in kit: GeniusLocusKit, owner: OwnerCredentials
    ) async throws -> EstateHandle {
        let storage = InMemoryStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .inMemory))
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: fixtureCaptureInstant)
        return try await kit.open(
            storage: storage, owner: owner, identityKeyStore: InMemoryEstateIdentityKeyStore(),
            now: fixtureCaptureInstant)
    }

    func capture(
        _ kit: GeniusLocusKit, _ handle: EstateHandle,
        content: String, room: String
    ) async throws -> String {
        let frame = CaptureFrame(
            content: content,
            channel: .typed,
            room: room,
            latticeAnchor: .udc("004"),
            addedBy: "lens-tests",
            embeddingModelID: "test-model-v1")
        return try await kit.capture(handle, frame, now: fixtureCaptureInstant).id
    }

    func addTunnel(
        _ kit: GeniusLocusKit, _ handle: EstateHandle,
        wing: String, src: String, tgt: String
    ) async throws {
        let frame = TunnelCaptureFrame(
            sourceWing: wing, sourceRoom: "r",
            targetWing: wing, targetRoom: "r",
            label: "relates", addedBy: "lens-tests",
            sourceDrawerId: src, targetDrawerId: tgt, kind: .references)
        _ = try await kit.captureTunnel(handle, frame, now: fixtureCaptureInstant)
    }

    func text(_ result: JSONValue) throws -> String {
        let obj = try #require(result.objectValue)
        #expect(obj["isError"]?.boolValue == false)
        return try #require(
            obj["content"]?.arrayValue?.first?.objectValue?["text"]?.stringValue)
    }

    /// v2 lens/recall operations carry their typed payload in
    /// `structuredContent.data`, not in the rendered `content[0].text` (which
    /// is only a short compact summary). Every dispatch-through
    /// assertion in this suite that pins a ranking, a count, or a field value
    /// reads it from here rather than scraping the compact text.
    func data(_ result: JSONValue) throws -> [String: JSONValue] {
        let obj = try #require(result.objectValue)
        #expect(obj["isError"]?.boolValue == false)
        return try #require(
            obj["structuredContent"]?.objectValue?["data"]?.objectValue)
    }

    /// Flatten `moot_estate_map`'s wings/rooms tree into the set of room
    /// names it surfaced, for sensitivity-gate assertions that only care
    /// whether a given room is present or absent.
    func roomNames(in mapData: [String: JSONValue]) throws -> Set<String> {
        let wings = try #require(mapData["wings"]?.arrayValue)
        return Set(wings.flatMap { wing -> [String] in
            (wing.objectValue?["rooms"]?.arrayValue ?? []).compactMap {
                $0.objectValue?["name"]?.stringValue
            }
        })
    }

    /// Helper: capture a drawer with an explicit sensitivity tier.
    /// Used by the policy-gate, contradiction-lens and dense-row tests to seed drawers at their tiers.
    func captureWithSensitivity(
        _ kit: GeniusLocusKit, _ handle: EstateHandle,
        content: String, room: String,
        sensitivity: AdjectiveSensitivity
    ) async throws -> Drawer {
        return try await kit.capture(handle, CaptureFrame(
            content: content,
            channel: .typed,
            room: room,
            latticeAnchor: .udc("004"),
            addedBy: "policy-gate-test",
            embeddingModelID: "test-model-v1",
            sensitivity: sensitivity), now: fixtureCaptureInstant)
    }
}
