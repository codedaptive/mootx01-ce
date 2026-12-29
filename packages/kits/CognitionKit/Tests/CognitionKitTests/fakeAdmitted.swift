// fakeAdmitted.swift
//
// The rows a fake recall frame's filters admit, in the frame's ordering;
// shared by fakeFrameRecall and fakeScoredRows.

import Foundation
@testable import GeniusLocusKit
import LocusKit
@testable import NeuronKit
@testable import CognitionKit

/// The rows the frame's filters admit, in the frame's ordering, uncut and
/// with their bodies.
func fakeAdmitted(_ rows: [Drawer], _ frame: LocusKit.RecallFrame) -> [Drawer] {
    let admitted = rows.filter { drawer in frame.filterChain.allSatisfy { fakeFilterAdmits($0, drawer) } }
    switch frame.ordering {
    case .byEventTimeDesc: return admitted.sorted { $0.eventTime > $1.eventTime }
    case .byEventTimeAsc: return admitted.sorted { $0.eventTime < $1.eventTime }
    case .byRoomAsc: return admitted.sorted { $0.parentNodeId < $1.parentNodeId }
    }
}

private func fakeFilterAdmits(_ filter: LocusKit.Filter, _ drawer: Drawer) -> Bool {
    switch filter {
    case .contentMatches(let text): drawer.content.localizedCaseInsensitiveContains(text)
    case .idIn(let ids): ids.contains(drawer.id)
    case .all(let filters): filters.allSatisfy { fakeFilterAdmits($0, drawer) }
    case .any(let filters): filters.isEmpty || filters.contains { fakeFilterAdmits($0, drawer) }
    default: true
    }
}
