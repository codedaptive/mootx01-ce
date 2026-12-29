import Testing
import SubstrateTypes
import Foundation
@testable import LocusKit

extension CaptureTunnelTests {
    // MARK: - originClass round-trip tests

    /// Verify the default `originClass` is `.userExplicit` and that the
    /// captured tunnel's `operationalBitmap` is zero (raw 0 at bits 6–8).
    @Test("default originClass is .userExplicit and produces zero operationalBitmap")
    func originClassDefault() async throws {
        let estate = try await makeEstate()
        let frame = sampleFrame() // originClass defaults to .userExplicit
        let captured = try await estate.capture(frame, now: Date(timeIntervalSince1970: 1_700_000_000))
        #expect(captured.originClass == .userExplicit)
        #expect(captured.operationalBitmap == 0)
        let loaded = try #require(try await estate._peekTunnel(id: captured.id))
        #expect(loaded.originClass == .userExplicit)
        #expect(loaded.operationalBitmap == 0)
    }

    /// Round-trip all five `TunnelOriginClass` raw values through capture
    /// and verify both the decoded enum and the raw bit pattern persist correctly.
    @Test("originClass round-trips all five raw values")
    func originClassRoundTripsAllFiveRaws() async throws {
        let estate = try await makeEstate()
        let cases: [(TunnelOriginClass, Int64)] = [
            (.userExplicit, 0 << 6),   // raw 0 → bits 6–8 = 0
            (.derived,      1 << 6),   // raw 1 → bits 6–8 = 1
            (.imported,     2 << 6),   // raw 2 → bits 6–8 = 2
            (.federatedSync, 3 << 6),  // raw 3 → bits 6–8 = 3
            (.migration,    4 << 6),   // raw 4 → bits 6–8 = 4
        ]
        for (originClass, expectedBits) in cases {
            var frame = sampleFrame(label: "test-\(originClass.rawValue)")
            frame.originClass = originClass
            let captured = try await estate.capture(frame, now: Date(timeIntervalSince1970: 1_700_000_000))
            let loaded = try #require(try await estate._peekTunnel(id: captured.id))
            #expect(loaded.originClass == originClass)
            #expect(loaded.operationalBitmap == expectedBits)
        }
    }

    /// Verify `.imported` (raw 2) encodes to the exact bit pattern `2 << 6 = 128 = 0x80`.
    @Test("imported originClass encodes to operationalBitmap == 0x80 and rawValue == 2")
    func importedOriginClassBitPattern() async throws {
        let estate = try await makeEstate()
        var frame = sampleFrame(label: "imported-link")
        frame.originClass = .imported
        let captured = try await estate.capture(frame, now: Date(timeIntervalSince1970: 1_700_000_000))
        let loaded = try #require(try await estate._peekTunnel(id: captured.id))
        #expect(loaded.operationalBitmap == (2 << 6))
        #expect(loaded.originClass.rawValue == 2)
        #expect(loaded.originClass == .imported)
    }
}
