import Foundation
import Testing
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import GeniusLocusKitTestSupport
@testable import GeniusLocusKit

enum TopologySignatureNodeWrite {
    case wing, room, chest, tombstoneRoom, reviveChest
}

extension TopologyChangeSignatureTests {
    func signatureDrawer(_ kit: GeniusLocusKit, _ handle: EstateHandle, text: String) async throws -> Drawer {
        try await kit.capture(handle, CaptureFrame(
            content: text, channel: .typed, room: "room", latticeAnchor: .udc("001"),
            addedBy: "node-tree-tests", embeddingModelID: "test-v1", wing: "wing"),
            now: Date(timeIntervalSince1970: 1_700_000))
    }

    func signatureTunnel(_ kit: GeniusLocusKit, _ handle: EstateHandle, a: String, b: String) async throws -> Tunnel {
        try await kit.captureTunnel(handle, TunnelCaptureFrame(
            sourceWing: "wing", sourceRoom: "room", targetWing: "wing", targetRoom: "room",
            label: "related", addedBy: "test", sourceDrawerId: a, targetDrawerId: b),
            now: Date(timeIntervalSince1970: 1_700_000))
    }

    func proposedTunnel(owner: String) async throws -> (GeniusLocusKit, EstateHandle, String) {
        let (kit, handle, _, vectors) = try await makeKit(owner: owner)
        _ = try await plant("the api timeout is 30 seconds", kit: kit, handle: handle, vectorStore: vectors)
        _ = try await plant("the api timeout is 90 seconds", kit: kit, handle: handle, vectorStore: vectors)
        let report = try await kit.proposeConflictTunnels(in: handle, now: t0)
        return (kit, handle, try #require(report.proposedTier3IDs.first))
    }
}
