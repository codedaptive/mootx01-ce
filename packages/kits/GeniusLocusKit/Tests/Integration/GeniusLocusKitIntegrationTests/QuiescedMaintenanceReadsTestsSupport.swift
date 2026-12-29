import LocusKit
@testable import GeniusLocusKit

enum HandleRead: String, CaseIterable, Sendable {
    case activeTunnelsFrom, activeTunnelsTo, activeTunnelsTouching, kgFacts, recallKGFactTimeline
    case tunnelsAmongEmpty, chainWalkEmpty, applyRevisionsEmpty
    case occupiedLineageIDsEmpty, drawersCarryingLineagesEmpty
    case boundRowsEmpty, spanScoresEmpty

    func run(_ kit: GeniusLocusKit, _ handle: EstateHandle) async throws {
        switch self {
        case .activeTunnelsFrom:
            _ = try await kit.activeTunnels(in: handle, from: "x")
        case .activeTunnelsTo:
            _ = try await kit.activeTunnels(in: handle, to: "x")
        case .activeTunnelsTouching:
            _ = try await kit.activeTunnels(in: handle, kinds: Set(TunnelKind.allCases), touching: ["x"], direction: .both)
        case .kgFacts:
            _ = try await kit.kgFacts(in: handle)
        case .recallKGFactTimeline:
            _ = try await kit.recallKGFactTimeline(handle)
        case .tunnelsAmongEmpty:
            _ = try await kit.tunnelsAmong(handle, ids: [], kinds: Set(TunnelKind.allCases))
        case .chainWalkEmpty:
            _ = try await kit.chainWalk(handle, anchors: [], kinds: [], direction: .both, depth: 1)
        case .applyRevisionsEmpty:
            _ = try await kit.applyRevisions(handle, units: [])
        case .occupiedLineageIDsEmpty:
            _ = try await kit.occupiedLineageIDs(handle, among: [])
        case .drawersCarryingLineagesEmpty:
            _ = try await kit.drawers(in: handle, carryingLineages: [])
        case .boundRowsEmpty:
            _ = try await kit.boundRows(handle, ids: [], filter: .currentlyBelieve)
        case .spanScoresEmpty:
            _ = try await kit.spanScores(handle, ids: [], query: "")
        }
    }
}
