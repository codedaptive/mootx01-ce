import Testing
import SubstrateTypes
import Foundation
@testable import LocusKit

/// Conformance for standalone tunnel capture: `Estate.capture(TunnelCaptureFrame)`.
@Suite("CaptureTunnelTests", .scratchDirectory)
struct CaptureTunnelTests {

    /// Build a fresh estate on a unique temp path. Mirrors
    /// `EstateVerbTests.makeEstate`.
    func makeEstate() async throws -> Estate {
        let dir = TestScratch.directory
            .appendingPathComponent("locuskit-cap-tunnel-\(UUID().uuidString)")
        try FileManager.default.createDirectory(at: dir, withIntermediateDirectories: true)
        let path = dir.appendingPathComponent("estate.sqlite3")
        return try await Estate.create(
            storage: TestStorage.sqlite(path),
            owner: OwnerCredentials(ownerIdentifier: "test-owner"),
            now: TestInstant.now
        )
    }

    func sampleFrame(
        label: String = "links",
        kind: TunnelKind = .references,
        sourceDrawerId: String? = nil,
        targetDrawerId: String? = nil
    ) -> TunnelCaptureFrame {
        TunnelCaptureFrame(
            sourceWing: "wing_a", sourceRoom: "room_1",
            targetWing: "wing_b", targetRoom: "room_2",
            label: label,
            addedBy: "bilby",
            sourceDrawerId: sourceDrawerId,
            targetDrawerId: targetDrawerId,
            kind: kind
        )
    }

    /// Build a drawer capture frame with the specified feature flags.
    func drawerFrameWithFlags(
        content: String,
        flags: DrawerFeatureFlags
    ) -> CaptureFrame {
        CaptureFrame(
            content: content,
            channel: .typed,
            room: "test-room",
            latticeAnchor: LatticeAnchor(udcCode: "004"),
            addedBy: "test-agent",
            embeddingModelID: "minilm-v6",
            featureFlags: flags
        )
    }
}
