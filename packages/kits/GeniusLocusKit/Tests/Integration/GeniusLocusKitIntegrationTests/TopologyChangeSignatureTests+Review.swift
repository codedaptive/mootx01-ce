import Foundation
import Testing
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import GeniusLocusKitTestSupport
@testable import GeniusLocusKit

extension TopologyChangeSignatureTests {
    @Test func firstEndorsementChangesSignature() async throws {
        let (kit, handle, id) = try await proposedTunnel(owner: "signature-endorse")
        #expect(try await kit.topologyChangeSignature(for: handle) == "2,1,0,0,0,0,1,0,0,3,0")
        _ = try await kit.endorseTunnel(in: handle, tunnelID: id, endorserID: "reviewer-a", tierLens: .lexicalValue, now: t0)
        #expect(try await kit.topologyChangeSignature(for: handle) == "2,1,0,0,1,0,1,0,0,3,0")
        try await kit.close(handle)
    }

    @Test func objectionAfterEndorsementChangesSignature() async throws {
        let (kit, handle, id) = try await proposedTunnel(owner: "signature-contested")
        _ = try await kit.endorseTunnel(in: handle, tunnelID: id, endorserID: "reviewer-a", tierLens: .lexicalValue, now: t0)
        #expect(try await kit.topologyChangeSignature(for: handle) == "2,1,0,0,1,0,1,0,0,3,0")
        _ = try await kit.objectToTunnel(in: handle, tunnelID: id, reviewerID: "reviewer-b", tierLens: .lexicalValue, now: t0)
        #expect(try await kit.topologyChangeSignature(for: handle) == "2,1,0,0,1,1,1,0,0,3,0")
        try await kit.close(handle)
    }

    @Test func objectionWithoutEndorsementChangesSignature() async throws {
        let (kit, handle, id) = try await proposedTunnel(owner: "signature-withdrawn")
        #expect(try await kit.topologyChangeSignature(for: handle) == "2,1,0,0,0,0,1,0,0,3,0")
        _ = try await kit.objectToTunnel(in: handle, tunnelID: id, reviewerID: "reviewer-b", tierLens: .lexicalValue, now: t0)
        #expect(try await kit.topologyChangeSignature(for: handle) == "2,1,0,0,0,0,0,0,1,3,0")
        try await kit.close(handle)
    }
}
