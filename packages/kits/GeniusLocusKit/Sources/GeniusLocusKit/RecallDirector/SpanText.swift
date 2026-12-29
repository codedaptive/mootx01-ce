import CorpusKit
import LocusKit

/// The text of a best span, cut from the content it was split from (S-493 item
/// 3, S-495). Computed on demand for a rendered row, never in the span stage,
/// which scores every buffer row. Nil means the caller falls back to its own
/// rendering.
public enum SpanText {
    /// The text from the first character of word `startWord` to the last
    /// character of word `endWord - 1` of `content`, or nil.
    ///
    /// Nil when `contentVersion` is empty or is not
    /// `SpanContentVersion.fnv1a64(content)`: the span row was stamped
    /// with the version of this text, so its word bounds index this text, and a
    /// changed content fails closed (the check is FNV-1a equality). Nil when the bounds are not a non-empty word range
    /// of `Spanner.wordRanges(content)`.
    ///
    /// The cut is taken in UTF-8 bytes on the unprojected content, then widened
    /// outward to whole Characters (extended grapheme clusters): the start moves
    /// down and the end moves up, because a word range can end inside a cluster
    /// (the accent of "cafe\u{0301}") and the cut must not split it.
    public static func cut(content: String, startWord: Int, endWord: Int, contentVersion: String) -> String? {
        guard !contentVersion.isEmpty, contentVersion == SpanContentVersion.fnv1a64(content) else { return nil }
        let ranges = Spanner.wordRanges(content)
        guard startWord >= 0, startWord < endWord, endWord <= ranges.count else { return nil }
        let (lo, hi) = characterBounds(
            content, lo: ranges[startWord].lowerBound, hi: ranges[endWord - 1].upperBound)
        return String(decoding: content.utf8.dropFirst(lo).prefix(hi - lo), as: UTF8.self)
    }

    /// The nearest Character boundary at or before `lo` and the nearest at or
    /// after `hi`, as UTF-8 offsets; the end of the string is a boundary. Walks
    /// the boundaries instead of rounding a `String.Index`, which rounds a
    /// misaligned index down, the wrong way for `hi`.
    private static func characterBounds(_ content: String, lo: Int, hi: Int) -> (Int, Int) {
        var widenedLo = 0
        var offset = 0
        for character in content {
            if offset <= lo { widenedLo = offset }
            if offset >= hi { return (widenedLo, offset) }
            offset += character.utf8.count
        }
        return (widenedLo, offset)
    }
}
