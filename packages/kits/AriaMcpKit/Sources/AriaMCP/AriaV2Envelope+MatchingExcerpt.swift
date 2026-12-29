/// The search row's excerpt of the passage that matched the query.
extension AriaV2Envelope {
    /// The search row's excerpt: the passage of `content` that matched `query`,
    /// not the head of the record. A reader that saw only the opening turn
    /// would skip a top-ranked memory whose answer sits later in the same
    /// record; the excerpt is a breadcrumb into the memory, the rank is the
    /// computed match.
    ///
    /// Deterministic: the excerpt bytes are part of the wire contract. Query
    /// terms are the ASCII-lowercased alphanumeric runs of `query` of three
    /// scalars or more, distinct, in order. Every occurrence of a term in the ASCII-lowercased
    /// content is an anchor; the anchor whose following 512-scalar window holds
    /// the most distinct terms wins, the earliest on ties. The excerpt is the
    /// 512-scalar window that starts `excerptLeadScalars` before the anchor
    /// (clamped to the record), prefixed with "…" and shortened by one scalar
    /// when it does not start at the head, so the row stays within the frozen
    /// 512-scalar compact form. No term found, or no query: the head, as
    /// `compactText` renders it. ASCII-only lowercasing keeps scalar offsets
    /// identical between the folded and the original text.
    public static func matchingExcerpt(_ content: String, query: String?) -> String {
        let scalars = Array(content.unicodeScalars)
        guard scalars.count > compactTextScalarLimit else { return content }
        guard let query else { return compactText(content) }
        func fold(_ s: Unicode.Scalar) -> Unicode.Scalar {
            (s.value >= 65 && s.value <= 90) ? Unicode.Scalar(s.value + 32)! : s
        }
        let folded = scalars.map(fold)
        var terms: [[Unicode.Scalar]] = []
        var run: [Unicode.Scalar] = []
        for s in query.unicodeScalars + [" "] {
            if s.properties.isAlphabetic || s.properties.numericType != nil {
                run.append(fold(s))
            } else {
                if run.count >= 3, !terms.contains(run) { terms.append(run) }
                run = []
            }
        }
        if terms.isEmpty { return compactText(content) }
        var hits: [(Int, Int)] = []
        for (ti, term) in terms.enumerated() {
            let n = term.count
            guard n <= folded.count else { continue }
            for pos in 0...(folded.count - n) where Array(folded[pos..<pos + n]) == term {
                hits.append((pos, ti))
            }
        }
        if hits.isEmpty { return compactText(content) }
        hits.sort { $0.0 != $1.0 ? $0.0 < $1.0 : $0.1 < $1.1 }
        var best: (score: Int, anchor: Int)? = nil
        for (anchor, _) in hits {
            let end = anchor + compactTextScalarLimit
            var seen = [Bool](repeating: false, count: terms.count)
            for (pos, ti) in hits where pos >= anchor && pos < end { seen[ti] = true }
            let distinct = seen.filter { $0 }.count
            if let b = best, b.score >= distinct { continue }
            best = (distinct, anchor)
        }
        let anchor = best!.anchor
        let start = min(max(anchor - excerptLeadScalars, 0), max(scalars.count - compactTextScalarLimit, 0))
        if start == 0 {
            return String(String.UnicodeScalarView(scalars[0..<compactTextScalarLimit]))
        }
        var view = String.UnicodeScalarView()
        view.append("\u{2026}")
        view.append(contentsOf: scalars[start..<(start + compactTextScalarLimit - 1)])
        return String(view)
    }
}
