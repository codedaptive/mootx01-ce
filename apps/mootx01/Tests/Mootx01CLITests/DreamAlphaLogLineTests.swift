// DreamAlphaLogLineTests.swift

#if os(macOS)
import Foundation
import LocusKit
import Testing
@testable import mootx01
@testable import NeuronKit

@Suite("mootx01 dream REM-ALPHA log line")
struct DreamAlphaLogLineTests {
    /// Swift twin of Rust `commands::dream::tests::alpha_cycle_log_line_reports_dreamed_tunnel_pairs`
    /// (apps/mootx01/rust/src/commands/dream/alpha_cycle_log_line.rs).
    @Test func alphaCycleLogLineReportsDreamedTunnelPairs() {
        let report = DreamingCycleReport(
            tickedAt: Date(timeIntervalSince1970: 0),
            candidatesConsidered: 11,
            proposalsEmitted: [],
            dreamedTunnelPairs: [
                DreamTunnelPair(sourceDrawerID: "drawer-1", targetDrawerID: "drawer-2"),
                DreamTunnelPair(sourceDrawerID: "drawer-3", targetDrawerID: "drawer-4"),
                DreamTunnelPair(sourceDrawerID: "drawer-5", targetDrawerID: "drawer-6"),
            ],
            suppressedDuplicates: 2,
            belowThreshold: 0,
            candidateScores: [:],
            rewardByTarget: [:],
            diaryEntry: DiaryEntry(
                id: "diary-1", agentName: "agent", entry: "", topic: "", wing: "", room: "",
                filedAt: Date(timeIntervalSince1970: 0), embeddingModelID: "")
        )

        #expect(DreamCommand.alphaCycleLogLine(report, estateName: "dream-log-fixture") ==
            "mootx01 dream: REM-ALPHA cycle complete — 3 dreamed tunnel pair(s), 11 candidate(s) considered, 2 suppressed for estate 'dream-log-fixture'")
    }
}
#endif
