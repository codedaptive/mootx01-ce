// makePackagerHit.swift
// The RecallHit fixture the GLKResultsPackagerTests files share; design notes
// in GLKResultsPackagerTests.swift.

import Foundation
import LocusKit
@testable import GeniusLocusKit

/// Build a RecallHit with the given final score and optional span evidence.
///
/// - Parameters:
///   - id: Drawer row identifier (RowID string).
///   - finalScore: Value used for scoring and margin computation.
///   - spanEvidence: Optional (lexicalRank, cosine) pair. When present a
///     `SpanRerankHit` is attached so the packager's footrule (m2) and cosine
///     spread (m3) read encoder evidence. When nil the hit carries no span
///     signal (the stage did not score it).
///   - drawer: Optional hydrated drawer (required for m4 containment).
func makePackagerHit(
    id: String = UUID().uuidString,
    finalScore: Float,
    spanEvidence: (lexicalRank: Int, cosine: Float)? = nil,
    drawer: LocusKit.Drawer? = nil
) -> RecallHit {
    let spanHit = spanEvidence.map { ev in
        SpanRerankHit(
            itemID: id,
            bestSpanIndex: 0,
            bestSpanStart: 0,
            bestSpanEnd: 0,
            cosine: ev.cosine,
            bm25Rank: ev.lexicalRank)
    }
    return RecallHit(
        id: id,
        drawer: drawer,
        sources: [.locusBitmap],
        score: RecallScoreVector(
            locus: finalScore,
            bm25: 0,
            vector: 0,
            fieldFit: 0,
            coOccurrence: 0,
            temporal: 0,
            graph: 0,
            preference: 0,
            redundancyPenalty: 0,
            final: finalScore,
            dense: 0
        ),
        explanation: [],
        spanHit: spanHit
    )
}
