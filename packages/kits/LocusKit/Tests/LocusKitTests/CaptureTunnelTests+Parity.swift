import Testing
import SubstrateTypes
import Foundation
@testable import LocusKit

extension CaptureTunnelTests {
    // MARK: - Swift/Rust bitmap parity assertions

    /// Pins `.imported` to `0x80` (2 << 6). The Rust port asserts the same value.
    @Test("imported originClass encoded value is 0x80 (matches Rust conformance)")
    func importedOriginClassSwiftRustParity() async throws {
        let estate = try await makeEstate()
        var frame = sampleFrame(label: "parity")
        frame.originClass = .imported
        let captured = try await estate.capture(frame, now: Date(timeIntervalSince1970: 1_700_000_000))
        // imported (raw 2) at shift 6 → 2 << 6 = 0x80 = 128.
        #expect(captured.operationalBitmap == 0x80)
    }

    /// Pins `[.hasLinks, .hasAttachments]` to `0x9000` in the feature-flags region.
    /// The Rust port asserts the same value.
    @Test("hasLinks+hasAttachments encoded value is 0x9000 (matches Rust conformance)")
    func featureFlagsSwiftRustParity() async throws {
        let estate = try await makeEstate()
        let drawer = try await estate.capture(drawerFrameWithFlags(
            content: "parity",
            flags: [.hasLinks, .hasAttachments]
        ), now: Date(timeIntervalSince1970: 1_700_000_000))
        // hasLinks = 1<<15 = 0x8000, hasAttachments = 1<<12 = 0x1000 → 0x9000
        #expect(drawer.operationalBitmap & 0xFFF000 == 0x9000)
    }
}
