import Testing
import SubstrateTypes
import Foundation
import PersistenceKit
@testable import LocusKit

/// Round-trip tests for every `MutationKind` case in `Estate.mutate`.
/// Each test verifies the state-cluster transition (or guard condition)
/// documented in `Estate+mutate.swift` and cookbook §7.8.3.
@Suite("Estate.mutate — full MutationKind coverage per cookbook §7.8.3", .scratchDirectory)
struct MutateMutationKindTests {

    // MARK: - Fixture helpers

    /// Fresh estate on a unique temp path.
    func makeEstate() async throws -> Estate {
        try await makeEstateWithStorage().estate
    }

    /// Fresh estate on a unique temp path, with the storage handle it was created on.
    /// Tests that stage a state through a raw row update need the handle.
    func makeEstateWithStorage() async throws -> (estate: Estate, storage: any Storage) {
        let dir = TestScratch.directory
            .appendingPathComponent("mutate-kind-tests-\(UUID().uuidString)")
        try FileManager.default.createDirectory(at: dir, withIntermediateDirectories: true)
        let path = dir.appendingPathComponent("estate.sqlite3")
        let storage: any Storage = TestStorage.sqlite(path)
        let estate = try await Estate.create(
            storage: storage,
            owner: OwnerCredentials(ownerIdentifier: "test-owner"),
            now: TestInstant.now
        )
        return (estate, storage)
    }

    /// Capture a drawer in `.active` state (the default for all captured rows).
    func captureActive(in estate: Estate, content: String = "test") async throws -> Drawer {
        try await estate.capture(CaptureFrame(
            content: content,
            channel: .typed,
            room: "test-room",
            latticeAnchor: LatticeAnchor(udcCode: "004"),
            addedBy: "test-agent",
            embeddingModelID: "minilm-v6"
        ), now: Date(timeIntervalSince1970: 1_700_000_000))
    }

    /// Read back a drawer via the internal peek helper.
    func peek(_ estate: Estate, id: String) async throws -> Drawer {
        try #require(try await estate._peekDrawer(id: id))
    }

    /// An accepted drawer at canonical trust.
    func captureAccepted(in estate: Estate) async throws -> Drawer {
        let drawer = try await captureActive(in: estate)
        try await estate.mutate(rowID: drawer.id, kind: .correctTrust(.canonical), now: TestInstant.now)
        try await estate.mutate(rowID: drawer.id, kind: .accept, now: TestInstant.now)
        #expect(try await peek(estate, id: drawer.id).state == .accepted)
        return drawer
    }
}
