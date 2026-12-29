import Foundation
import CorpusKitProviders
import FactExtractionKit

extension RuntimeArcticFactSelector {
    /// The selector span split (rule `spanRuleVersion`), the rule both ports
    /// follow (the Rust twin is `split_source` in
    /// `rust-providers/src/arctic_selector.rs`; the shared vector is
    /// `Tests/Conformance/arctic_span_split_v2.json`, written from the model lab's reference implementation in
    /// `shared/common/spans.py` `split`).
    ///
    /// Works over Unicode scalars. From each start the end is the longest prefix
    /// whose content pieces (no `[CLS]`/`[SEP]`) number at most
    /// `maximumContentTokens` (`longestFittingEnd`). When that end is before the
    /// end of the text, it moves back to just after the last `\n`, or the last
    /// ASCII `.`, `!` or `?` whose next scalar (which may lie past the window) is
    /// whitespace or a newline, provided the span up to that boundary also fits;
    /// a boundary whose span would be over the budget is skipped for the next
    /// earlier one. With no boundary that fits the end is kept, so an overlong
    /// sentence splits mid-word at an exact scalar offset. Every span fits: its
    /// end was counted.
    ///
    /// - Throws: `FactExtractionError.invalidRequest` when the budget is outside
    ///   1...2046, or when no prefix from a start fits the budget.
    public static func splitSource(text: String, maximumContentTokens: Int,
                                   tokenizer: WordPieceTokenizer) throws -> [FactTemplateSourceSpan] {
        guard maximumContentTokens > 0, maximumContentTokens <= maximumSpanBudget else { throw FactExtractionError.invalidRequest("invalid selector token budget") }
        let scalars = Array(text.unicodeScalars)
        func slice(_ a: Int, _ b: Int) -> String { String(String.UnicodeScalarView(scalars[a..<b])) }
        // `tokenize` adds [CLS] and [SEP], so `+ 2` compares content pieces to the budget.
        func fits(_ a: Int, _ b: Int) -> Bool { tokenizer.tokenize(slice(a, b)).count <= maximumContentTokens + 2 }
        var result: [FactTemplateSourceSpan] = [], start = 0
        while start < scalars.count {
            var end = longestFittingEnd(scalars, start: start, limit: maximumContentTokens) { fits(start, $0) }
            guard end > start else { throw FactExtractionError.invalidRequest("selector cannot split source") }
            if end < scalars.count {
                // Prefer a sentence boundary that fits; an overlong sentence uses the exact source prefix.
                if let boundary = (start..<end).reversed().first(where: { index in
                    (scalars[index] == "\n" || ([".", "!", "?"].contains(String(scalars[index]))
                        && index + 1 < scalars.count && CharacterSet.whitespacesAndNewlines.contains(scalars[index + 1])))
                        && fits(start, index + 1)
                }) { end = boundary + 1 }
            }
            result.append(.init(text: slice(start, end), startScalar: start, endScalar: end)); start = end
        }
        return result
    }

    /// The scalars after which, or before which, the BERT pre-tokenizer always
    /// cuts and the normalizer keeps the cut: ASCII space, tab, `\n`, `\r`. A
    /// deliberate subset of the tokenizer's whitespace (it adds the other Zs
    /// scalars), so an end next to one of these is a cut whatever the text holds.
    private static let tokenCuts: Set<Unicode.Scalar> = [" ", "\t", "\n", "\r"]

    /// The largest end in `start + 1...scalars.count` for which `fits(end)`, or
    /// `start` when none does; the model lab's reference implementation in
    /// `shared/common/spans.py` `longest_fitting_end`.
    ///
    /// Exact without assuming the count grows with the prefix. At a cut (an end
    /// next to a `tokenCuts` scalar, or the end of the text) the normalizer and
    /// pre-tokenizer work scalar by scalar and split there, so the pieces of any
    /// longer prefix begin with the pieces up to the cut: over cuts the count
    /// never falls, and every end at or after a cut that does not fit does not
    /// fit either. So: binary search the cuts for the last one that fits; the
    /// next cut does not, so only the ends strictly between them (inside one
    /// run without a cut) can beat it; scan those downward and take the first
    /// that fits. Every answer is a real count.
    ///
    /// The search window starts at about three times a span's scalars at the
    /// limit (`16 * limit + 64`) and doubles while its last cut still fits, so a
    /// long text is never tokenized whole from every start.
    private static func longestFittingEnd(_ scalars: [Unicode.Scalar], start: Int, limit: Int,
                                          fits: (Int) -> Bool) -> Int {
        let n = scalars.count
        func isCut(_ end: Int) -> Bool {
            end == n || tokenCuts.contains(scalars[end - 1]) || tokenCuts.contains(scalars[end])
        }
        var window = 16 * limit + 64, last = n
        while true {
            last = min(n, start + window)
            while !isCut(last) { last += 1 }
            if last == n || !fits(last) { break }
            window *= 2
        }
        if last == n && fits(n) { return n }
        // The cuts before `last`, then `last`, which does not fit.
        let cuts = (start + 1..<last).filter(isCut) + [last]
        var low = 0, high = cuts.count - 1, best = -1
        while low <= high {
            let mid = (low + high) / 2
            if fits(cuts[mid]) { best = mid; low = mid + 1 } else { high = mid - 1 }
        }
        let fitting = best >= 0 ? cuts[best] : start
        var end = cuts[best + 1] - 1
        while end > fitting {
            if fits(end) { return end }
            end -= 1
        }
        return fitting
    }
}
