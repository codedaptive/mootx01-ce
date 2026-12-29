import Testing
import Foundation
import LocusKit
import SubstrateTypes
@testable import GeniusLocusKit

/// R-284: the GeniusLocusKit dream sink writes a gated REM-ALPHA co-recall
/// pair with no tunnel as one dreamed tunnel, under the candidate's id, with
/// one capture audit event. The entry point is
/// `writeDreamedTunnels(in:_:limit:changedBy:now:)`, the GLK method
/// NeuronKit's `EstateDreamingSink` calls for the dreaming daemon.
/// Twin of `rust/tests/dreamed_tunnel_sink_tests.rs`.
@Suite("GLK dream sink: create (R-284)")
struct DreamedTunnelCreateTests: DreamedTunnelSinkSuite {

    // Gate 1: a gated candidate with no tunnel for the pair writes exactly one
    // tunnel, with dreamed provenance and the candidate's id, and one audit event.
    @Test("a gated candidate creates one dreamed tunnel, audited")
    func gatedCandidateCreatesOneDreamedTunnel() async throws {
        let (kit, handle, estate) = try await openEstate()
        let a = try await drawer(kit, handle, "alpha")
        let b = try await drawer(kit, handle, "beta")
        let id = UUID()

        let report = try await kit.writeDreamedTunnels(
            in: handle, [gated(a, b, id: id)], limit: 10, changedBy: "dreaming-daemon", now: Self.now)

        #expect(report.outcomes == [.created(tunnelID: id.uuidString)])
        let pair = try await tunnels(for: a, b, in: estate)
        #expect(pair.count == 1)
        let tunnel = try #require(pair.first)
        #expect(tunnel.id == id.uuidString)
        #expect(tunnel.isDreamed)
        #expect(!tunnel.isRetired)
        #expect(tunnel.lifecycle == .active)
        #expect(tunnel.originClass == .derived)
        #expect(tunnel.addedBy == "dreaming-daemon")
        #expect(tunnel.kind == .references)
        #expect(tunnel.label == "co-recall")
        #expect(tunnel.sourceDrawerId == a && tunnel.targetDrawerId == b)
        #expect(tunnel.sourceRoom == "dream-room" && tunnel.targetRoom == "dream-room")
        let trail = try await estate.auditTrail(rowID: tunnel.id)
        #expect(trail.count == 1)
        #expect(trail.first?.verb == "capture")
        #expect(trail.first?.reason == nil)
        let event = try #require(trail.first)
        #expect(event.hlc.physicalTime >= EpochMillis.from(Self.now))
        #expect(trail.first?.afterBitmaps.adjective == tunnel.adjectiveBitmap)
        #expect(trail.first?.beforeBitmaps == nil)
        #expect(trail.first?.afterBitmaps.provenance == tunnel.provenanceBitmap)
        #expect(trail.first?.afterBitmaps.operational == tunnel.operationalBitmap)
        #expect(trail.first?.actor == "dreaming-daemon")
    }

    @Test("a created tunnel ID is an uppercase UUID string")
    func createdTunnelIDIsUppercaseUUIDString() async throws {
        let (kit, handle, estate) = try await openEstate()
        let a = try await drawer(kit, handle, "alpha")
        let b = try await drawer(kit, handle, "beta")
        let id = try #require(UUID(uuidString: "a1b2c3d4-e5f6-4a7b-8c9d-0e1f2a3b4c5d"))

        let report = try await kit.writeDreamedTunnels(
            in: handle, [gated(a, b, id: id)], limit: 10, changedBy: "dreaming-daemon", now: Self.now)

        #expect(report.outcomes == [.created(tunnelID: "A1B2C3D4-E5F6-4A7B-8C9D-0E1F2A3B4C5D")])
        let pair = try await tunnels(for: a, b, in: estate)
        #expect(pair.count == 1)
        #expect(pair.first?.id == "A1B2C3D4-E5F6-4A7B-8C9D-0E1F2A3B4C5D")
    }
}
