import Testing
import Foundation
import LocusKit
@testable import GeniusLocusKit

/// R-284: the GeniusLocusKit dream sink writes nothing when the pair already
/// has a declared tunnel (left byte for byte) or a live dreamed tunnel, when
/// the candidate is ungated, or when an endpoint names no live drawer. The
/// entry point is `writeDreamedTunnels(in:_:limit:changedBy:now:)`, the GLK
/// method NeuronKit's `EstateDreamingSink` calls for the dreaming daemon.
/// Twin of `rust/tests/dreamed_tunnel_sink_tests.rs`.
@Suite("GLK dream sink: nothing written (R-284)")
struct DreamedTunnelUntouchedTests: DreamedTunnelSinkSuite {

    // Gate 3: a declared tunnel for the pair, in either endpoint order, blocks
    // creation and is left byte for byte as it was, with no audit event.
    @Test("a declared tunnel for the pair is untouched, byte for byte")
    func declaredTunnelIsUntouched() async throws {
        let (kit, handle, estate) = try await openEstate()
        let a = try await drawer(kit, handle, "alpha")
        let b = try await drawer(kit, handle, "beta")
        let declared = try await estate.capture(TunnelCaptureFrame(
            sourceWing: "w", sourceRoom: "dream-room", targetWing: "w", targetRoom: "dream-room",
            label: "declared", addedBy: "user", sourceDrawerId: b, targetDrawerId: a, kind: .references), now: Self.now)
        let before = try #require(try await estate.getTunnel(id: declared.id))
        #expect(!before.isDreamed)
        let auditBefore = try await auditCount(kit, handle)

        let report = try await kit.writeDreamedTunnels(
            in: handle, [gated(a, b)], limit: 10, changedBy: "dreaming-daemon", now: Self.now)

        #expect(report.outcomes == [.declaredTunnelPresent(tunnelID: declared.id)])
        #expect(try await auditCount(kit, handle) == auditBefore)
        #expect(try await estate.getTunnel(id: declared.id) == before)
        #expect(try await tunnels(for: a, b, in: estate).map(\.id) == [declared.id])
    }

    // Gate 4: a candidate that did not pass the § 12.5 gate writes nothing.
    @Test("an ungated candidate writes nothing")
    func ungatedCandidateWritesNothing() async throws {
        let (kit, handle, estate) = try await openEstate()
        let a = try await drawer(kit, handle, "alpha")
        let b = try await drawer(kit, handle, "beta")
        let candidate = DreamedTunnelCandidate(
            sourceDrawerID: a, targetDrawerID: b, gate: .notPassed, newTunnelID: UUID())
        let auditBefore = try await auditCount(kit, handle)

        let report = try await kit.writeDreamedTunnels(
            in: handle, [candidate], limit: 10, changedBy: "dreaming-daemon", now: Self.now)

        #expect(report.outcomes == [.gateNotPassed])
        #expect(try await estate.allTunnels().isEmpty)
        #expect(try await auditCount(kit, handle) == auditBefore)
    }

    // An active dreamed tunnel for the pair suppresses a second write, and a
    // repeated pair inside one batch is written once.
    @Test("an active dreamed tunnel suppresses a second write")
    func activeDreamedTunnelSuppresses() async throws {
        let (kit, handle, estate) = try await openEstate()
        let a = try await drawer(kit, handle, "alpha")
        let b = try await drawer(kit, handle, "beta")
        let id = UUID()

        let report = try await kit.writeDreamedTunnels(
            in: handle, [gated(a, b, id: id), gated(b, a)], limit: 10,
            changedBy: "dreaming-daemon", now: Self.now)

        #expect(report.outcomes == [
            .created(tunnelID: id.uuidString),
            .dreamedTunnelPresent(tunnelID: id.uuidString),
        ])
        #expect(try await tunnels(for: a, b, in: estate).count == 1)
    }

    // A candidate whose endpoint names no live drawer writes nothing.
    @Test("a missing endpoint writes nothing")
    func missingEndpointWritesNothing() async throws {
        let (kit, handle, estate) = try await openEstate()
        let a = try await drawer(kit, handle, "alpha")

        let report = try await kit.writeDreamedTunnels(
            in: handle, [gated(a, "no-such-drawer")], limit: 10,
            changedBy: "dreaming-daemon", now: Self.now)

        #expect(report.outcomes == [.endpointMissing(drawerID: "no-such-drawer")])
        #expect(try await estate.allTunnels().isEmpty)
    }
}
