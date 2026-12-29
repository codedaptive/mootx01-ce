// SubjectSurfaceTests+Support.swift: the estate, reply-reading and capture harness the SubjectSurfaceTests pieces share.
import Testing
import Foundation
import GeniusLocusKit
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import ServingLib
@testable import AriaMCP

extension SubjectSurfaceTests {

    // Pin fixture filing independently of wall-clock dispatch and trace reads.
    static let fixtureCaptureInstant = Date(timeIntervalSince1970: 1_700_000_000)

    // MARK: - Harness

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

    func text(of result: JSONValue) -> String {
        guard case let .object(obj) = result,
              case let .array(content)? = obj["content"],
              case let .object(first)? = content.first,
              case let .string(s)? = first["text"]
        else { return "" }
        return s
    }

    func isError(_ result: JSONValue) -> Bool {
        result.objectValue?["isError"]?.boolValue ?? false
    }

    /// Capture a subject-less drawer through the direct GLK seam — the
    /// intake-verb shape (frame without subject → born as debt).
    func captureWithoutSubject(
        kit: GeniusLocusKit, handle: EstateHandle, content: String, room: String
    ) async throws -> String {
        let frame = CaptureFrame(
            content: content,
            channel: .actuator,
            room: room,
            latticeAnchor: LatticeAnchor(udcCode: "000"),
            addedBy: "subject-surface-tests",
            embeddingModelID: "default",
            wing: LocusKit.defaultWingName
        )
        let drawer = try await kit.capture(handle, frame, mode: .regular, now: Self.fixtureCaptureInstant)
        return drawer.id
    }
}
