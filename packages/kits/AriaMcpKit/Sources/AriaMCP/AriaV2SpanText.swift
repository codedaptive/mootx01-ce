import GeniusLocusKit
import LocusKit

/// The span text a v2 recall row renders as column 3
/// (`CandidateRowData.spanText`), cut by GeniusLocusKit's `SpanText`.
enum AriaV2SpanText {
    /// The most words a row's span text carries (S-493 item 1). The cap is
    /// applied to the word range handed to `SpanText.cut`; AMK adds no cutting
    /// rule of its own (S-495).
    static let wordCap = 60

    /// The span text for `drawer`'s row, or nil, when the renderer falls back
    /// to the first sentence of the body.
    ///
    /// Nil without a span hit, and nil unless the drawer's provenance is
    /// admissible (`AriaV2RecallLensPrivacy.classify`): the projection withholds
    /// the body of every other drawer, so its row carries no span either. Nil
    /// when `SpanText.cut` refuses the hit (a stale content version, bounds
    /// outside the content).
    static func rowText(drawer: Drawer, spanHit: SpanRerankHit?) -> String? {
        guard let spanHit, AriaV2RecallLensPrivacy.classify(drawer) == .admissible else { return nil }
        let start: Int = spanHit.bestSpanStart
        // Saturating, so a malformed start near Int.max reaches `SpanText.cut`,
        // which refuses it, instead of trapping here.
        let capped: (partialValue: Int, overflow: Bool) = start.addingReportingOverflow(wordCap)
        let end: Int = min(spanHit.bestSpanEnd, capped.overflow ? Int.max : capped.partialValue)
        return SpanText.cut(
            content: drawer.content, startWord: start, endWord: end, contentVersion: spanHit.contentVersion)
    }
}
