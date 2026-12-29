import Foundation
import Testing
// No estate is opened here: the reader is built over injected closures.
@testable import NeuronKit

/// Tests empty GLK read results through the adapter's internal closure seam.
@Suite("EstateDreamingReader — production adapter integration")
struct EstateDreamingReaderTests {

    // MARK: - § 1  drainDreamingWindow — empty result

    @Test("drainDreamingWindow returns empty for a fresh estate")
    func drainDreamingWindowFreshEstate() async throws {
        let reader = EstateDreamingReader(
            recentRecallTraces: { _, _ in [] },
            drainDreamingItems: { [] },
            allTunnels: { [] },
            allActiveTunnels: { [] }
        )
        // An empty GLK drain, as a fresh estate returns, passes through as no pending windows.
        let windows = try await reader.drainDreamingWindow()
        #expect(windows.isEmpty, "fresh estate has no pending dreaming windows")
    }

    // MARK: - § 2  existingTunnels — injected empty result

    @Test("existingTunnels returns empty for a fresh estate")
    func existingTunnelsEmpty() async throws {
        let reader = EstateDreamingReader(
            recentRecallTraces: { _, _ in [] },
            drainDreamingItems: { [] },
            allTunnels: { [] },
            allActiveTunnels: { [] }
        )
        let tunnels = try await reader.existingTunnels()
        #expect(tunnels.isEmpty)
    }

    // MARK: - § 3  recentRecallTraces — injected empty result

    @Test("recentRecallTraces returns empty for a fresh estate")
    func recentRecallTracesEmpty() async throws {
        let reader = EstateDreamingReader(
            recentRecallTraces: { _, _ in [] },
            drainDreamingItems: { [] },
            allTunnels: { [] },
            allActiveTunnels: { [] }
        )
        let traces = try await reader.recentRecallTraces(
            since: Date(timeIntervalSince1970: 0),
            now: Date(timeIntervalSince1970: 9_999_999)
        )
        #expect(traces.isEmpty)
    }

}
