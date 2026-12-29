import Foundation
import Testing
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import GeniusLocusKitTestSupport
@testable import GeniusLocusKit

extension TopologyChangeSignatureTests {
    @Test func tunnelOnlyWriteAdvancesTunnelComponent() async throws {
        let (kit, handle) = try await openEstate(owner: "tunnel")
        let a = try await signatureDrawer(kit, handle, text: "a")
        let b = try await signatureDrawer(kit, handle, text: "b")
        #expect(try await kit.topologyChangeSignature(for: handle) == "2,0,0,0,0,0,0,0,0,3,0")
        _ = try await signatureTunnel(kit, handle, a: a.id, b: b.id)
        #expect(try await kit.topologyChangeSignature(for: handle) == "2,1,0,0,0,0,0,0,0,3,0")
        try await kit.close(handle)
    }

    @Test func kgFactOnlyWriteAdvancesKgFactComponent() async throws {
        let (kit, handle) = try await openEstate(owner: "kgfact")
        let drawer = try await signatureDrawer(kit, handle, text: "base")
        #expect(try await kit.topologyChangeSignature(for: handle) == "1,0,0,0,0,0,0,0,0,3,0")
        _ = try await kit.captureKGFact(handle, subject: "api", predicate: "timeout", object: "30 seconds", sourceDrawerID: drawer.id, now: Date(timeIntervalSince1970: 1_700_000))
        #expect(try await kit.topologyChangeSignature(for: handle) == "1,0,1,0,0,0,0,0,0,3,0")
        try await kit.close(handle)
    }

    @Test func retiredTunnelChangesSignature() async throws {
        let (kit, handle) = try await openEstate(owner: "retired")
        let a = try await signatureDrawer(kit, handle, text: "a")
        let b = try await signatureDrawer(kit, handle, text: "b")
        let tunnel = try await signatureTunnel(kit, handle, a: a.id, b: b.id)
        #expect(try await kit.topologyChangeSignature(for: handle) == "2,1,0,0,0,0,0,0,0,3,0")
        let estate = try await kit.estate(for: handle)
        try await estate.retireTunnel(id: tunnel.id, changedBy: "test", now: Date(timeIntervalSince1970: 1_700_000))
        #expect(try await kit.topologyChangeSignature(for: handle) == "2,1,0,1,0,0,0,0,0,3,0")
        try await kit.close(handle)
    }

    @Test func supersededTunnelChangesSignature() async throws {
        let (kit, handle) = try await openEstate(owner: "superseded")
        _ = try await kit.captureTunnel(handle, TunnelCaptureFrame(
            sourceWing: "wing", sourceRoom: "room", targetWing: "wing", targetRoom: "room",
            label: "related", addedBy: "test", lifecycle: .superseded), now: Date(timeIntervalSince1970: 1_700_000))
        #expect(try await kit.topologyChangeSignature(for: handle) == "0,1,0,0,0,0,0,1,0,1,0")
        try await kit.close(handle)
    }
}
