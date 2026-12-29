import Testing
import Foundation
import LocusKit
@testable import GeniusLocusKit

/// R-284: the GeniusLocusKit dream sink refuses a quiesced estate with
/// `estateQuiesced` and a closed handle, before anything is read or written.
/// The entry point is `writeDreamedTunnels(in:_:limit:changedBy:now:)`, the
/// GLK method NeuronKit's `EstateDreamingSink` calls for the dreaming daemon.
/// Twin of `rust/tests/dreamed_tunnel_sink_tests.rs`.
@Suite("GLK dream sink: refusal (R-284)")
struct DreamedTunnelRefusalTests: DreamedTunnelSinkSuite {

    // A quiesced estate refuses the write with estateQuiesced, as Rust does,
    // and nothing is written.
    @Test("a quiesced estate is refused")
    func quiescedEstateIsRefused() async throws {
        let (kit, handle, estate) = try await openEstate()
        let a = try await drawer(kit, handle, "alpha")
        let b = try await drawer(kit, handle, "beta")
        try await kit.quiesce(handle)

        do {
            _ = try await kit.writeDreamedTunnels(
                in: handle, [gated(a, b)], limit: 1, changedBy: "dreaming-daemon", now: Self.now)
            Issue.record("a quiesced estate accepted the write")
        } catch GeniusLocusKitError.estateQuiesced(let uuid) {
            #expect(uuid == handle.estateUUID)
        }
        #expect(try await estate.allTunnels().isEmpty)
    }

    // A stale handle is refused before anything is read or written.
    @Test("a closed handle is refused")
    func closedHandleIsRefused() async throws {
        let (kit, handle, _) = try await openEstate()
        try await kit.close(handle)
        await #expect(throws: GeniusLocusKitError.self) {
            _ = try await kit.writeDreamedTunnels(
                in: handle, [], limit: 10, changedBy: "dreaming-daemon", now: Self.now)
        }
    }
}
