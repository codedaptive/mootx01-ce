import Testing
import Foundation
import LocusKit
@testable import GeniusLocusKit

/// R-284: when the audit append fails, the GeniusLocusKit dream sink throws
/// the failure unchanged and leaves nothing written for that candidate: no
/// created tunnel, and a revival target keeps its retired bit. The entry point
/// is `writeDreamedTunnels(in:_:limit:changedBy:now:)`, the GLK method
/// NeuronKit's `EstateDreamingSink` calls for the dreaming daemon.
/// Twin of `rust/tests/dreamed_tunnel_sink_tests.rs`.
@Suite("GLK dream sink: audit failure (R-284)")
struct DreamedTunnelAuditFailureTests: DreamedTunnelSinkSuite {

    @Test("audit failure on create leaves no tunnel")
    func auditFailureOnCreateLeavesNoTunnel() async throws {
        let storage = RefusingAuditStorage()
        let (kit, handle, estate) = try await openEstate(storage: storage)
        let a = try await drawer(kit, handle, "alpha")
        let b = try await drawer(kit, handle, "beta")
        let auditBefore = try await auditCount(kit, handle)
        await storage.faults.arm()

        await #expect(throws: AuditRefusal.self) {
            _ = try await kit.writeDreamedTunnels(
                in: handle, [gated(a, b)], limit: 1, changedBy: "dreaming-daemon", now: Self.now)
        }

        #expect(try await tunnels(for: a, b, in: estate).isEmpty)
        #expect(try await auditCount(kit, handle) == auditBefore)
    }

    @Test("audit failure on revive keeps retired bit")
    func auditFailureOnReviveKeepsRetiredBit() async throws {
        let storage = RefusingAuditStorage()
        let (kit, handle, estate) = try await openEstate(storage: storage)
        let a = try await drawer(kit, handle, "alpha")
        let b = try await drawer(kit, handle, "beta")
        let id = UUID()
        _ = try await kit.writeDreamedTunnels(
            in: handle, [gated(a, b, id: id)], limit: 1, changedBy: "dreaming-daemon", now: Self.now)
        try await kit.retireTunnel(in: handle, id: id.uuidString, changedBy: "dreaming-daemon", now: Self.now)
        let before = try #require(try await estate.getTunnel(id: id.uuidString))
        #expect(before.isRetired)
        let auditBefore = try await auditCount(kit, handle)
        await storage.faults.arm()

        await #expect(throws: AuditRefusal.self) {
            _ = try await kit.writeDreamedTunnels(
                in: handle, [gated(b, a)], limit: 1, changedBy: "dreaming-daemon", now: Self.now)
        }

        let after = try #require(try await estate.getTunnel(id: id.uuidString))
        #expect(after.isRetired)
        #expect(after.adjectiveBitmap == before.adjectiveBitmap)
        #expect(after.operationalBitmap == before.operationalBitmap)
        #expect(after.provenanceBitmap == before.provenanceBitmap)
        #expect(try await auditCount(kit, handle) == auditBefore)
    }
}
