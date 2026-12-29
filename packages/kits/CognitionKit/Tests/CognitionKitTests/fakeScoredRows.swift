// fakeScoredRows.swift
//
// The frame-admitted rows in a fake estate's scored-lane order; shared by
// fakeUnionBestResult and fakeHybridRecall.

import Foundation
@testable import GeniusLocusKit
import LocusKit
@testable import NeuronKit
@testable import CognitionKit

/// The frame-admitted rows in the order `scoring`'s lanes rank them for
/// `query`, uncut and with their bodies.
func fakeScoredRows(
    _ rows: [Drawer], _ frame: LocusKit.RecallFrame, query: String, scoring: FakeScoring
) -> [Drawer] {
    let admitted = fakeAdmitted(rows, frame)
    guard scoring == .indexed, !query.isEmpty else { return admitted }
    let lead = fakeLexicalLead(admitted, query: query)
    let leadIDs = Set(lead.map(\.id))
    return lead + admitted.filter { !leadIDs.contains($0.id) }
}

/// The BM25 lane of an estate with a corpus registered: the rows that share a
/// word with `query`, most shared words first, ties in the rows' order.
private func fakeLexicalLead(_ rows: [Drawer], query: String) -> [Drawer] {
    let words = Set(query.lowercased().split(separator: " ").map(String.init))
    let shared = { (drawer: Drawer) in words.filter { drawer.content.lowercased().contains($0) }.count }
    return rows.enumerated()
        .map { (index: $0.offset, drawer: $0.element, shared: shared($0.element)) }
        .filter { $0.shared > 0 }
        .sorted { $0.shared != $1.shared ? $0.shared > $1.shared : $0.index < $1.index }
        .map { $0.drawer }
}
