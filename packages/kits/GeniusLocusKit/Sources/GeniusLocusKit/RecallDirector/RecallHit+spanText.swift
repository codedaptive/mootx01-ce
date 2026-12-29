import CorpusKit
import LocusKit

extension RecallHit {
    /// The best span's text for a rendered row: `SpanText.cut` over the
    /// hydrated drawer's content with `spanHit`'s word bounds and content
    /// version. Nil (the caller falls back) without a drawer or a span hit, or
    /// when `SpanText.cut` gives nil. A bitmapOnly hydration carries empty
    /// content, whose version no longer matches the span's, so it yields nil.
    public func spanText() -> String? {
        guard let drawer, let spanHit else { return nil }
        return SpanText.cut(
            content: drawer.content, startWord: spanHit.bestSpanStart,
            endWord: spanHit.bestSpanEnd, contentVersion: spanHit.contentVersion)
    }
}
