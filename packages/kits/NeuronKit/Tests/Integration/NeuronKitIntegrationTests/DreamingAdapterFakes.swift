import Foundation
import GeniusLocusKit
@testable import NeuronKit

/// Records adapter writes and returns a stored proposal with an ID distinct from its target.
actor DreamingAdapterWrites {
    nonisolated let estateUUID: UUID
    private(set) var proposals: [Proposal] = []
    private(set) var diaryEntries: [DiaryEntry] = []
    private(set) var dreamedCandidates: [DreamedTunnelCandidate] = []

    init(estateUUID: UUID) {
        self.estateUUID = estateUUID
    }

    nonisolated func makeSink() -> EstateDreamingSink {
        EstateDreamingSink(
            estateUUID: estateUUID,
            propose: { frame, _ in await self.storeProposal(frame) },
            addDiaryEntry: { entry, _ in await self.storeDiaryEntry(entry) },
            pruneRecallTraces: { _ in 0 },
            retireTunnel: { _, _, _ in },
            writeDreamedTunnels: { candidates, _, _, _ in await self.storeDreamedCandidates(candidates) },
            appendStartMarker: { _, _ in },
            appendEndMarker: { _, _ in }
        )
    }

    private func storeDreamedCandidates(_ candidates: [DreamedTunnelCandidate]) -> DreamedTunnelReport {
        dreamedCandidates.append(contentsOf: candidates)
        return DreamedTunnelReport(outcomes: [])
    }

    private func storeProposal(_ frame: ProposeFrame) -> Proposal {
        let stored = Proposal(
            id: "stored-proposal-\(proposals.count + 1)",
            targetRowID: frame.target,
            justification: frame.justification,
            latticeAnchor: .udc("547"),
            filedAt: Date(timeIntervalSince1970: 1_700_000_000)
        )
        proposals.append(stored)
        return stored
    }

    private func storeDiaryEntry(_ entry: DiaryEntry) {
        diaryEntries.append(entry)
    }
}

/// Pops one scripted drain batch per call; exhausted batches stay consumed.
actor ScriptedDreamingReader: DreamingSubstrateReader {
    private let traces: [RecallTraceItem]
    private var windowBatches: [[[String]]]

    init(traces: [RecallTraceItem] = [], windowBatches: [[[String]]] = []) {
        self.traces = traces
        self.windowBatches = windowBatches
    }

    func recentRecallTraces(since _: Date, now _: Date) async throws -> [RecallTraceItem] { traces }

    func drainDreamingWindow() async throws -> [[String]] {
        guard !windowBatches.isEmpty else { return [] }
        return windowBatches.removeFirst()
    }

    func existingTunnels() async throws -> [Tunnel] { [] }
}

struct TimerBoundaryCase: Sendable {
    let elapsed: TimeInterval
    let enqueue: Bool
    let fires: Bool
}
