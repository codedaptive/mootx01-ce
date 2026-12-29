import FactExtractionKit

/// The finder loop's finder side and C7-form runtime packing, as the
/// ai-model-lab handover (`docs/reference/loop-finder-handover.md` at
/// c49590de) specifies them: pure, with every model and tokenizer call a
/// closure. Offsets count Unicode scalars; the loop sorts and compares kinds
/// by their scalars (code-point order), not by Swift's canonical equivalence,
/// though a `[String: Double]` score map, unlike Rust's `BTreeMap`, holds one
/// entry for two canonically equal kind names. The product does not call it
/// yet. Rust: the free functions of
/// `rust-providers/src/fact_finder_loop.rs`.
public enum FactFinderLoop {
    /// A score computed by subtraction or division that is the threshold on
    /// paper counts as reaching it.
    public static let eps = 1e-9
    /// Joins the block texts of one payload.
    public static let joiner = " ... "

    private static let cuts: Set<Unicode.Scalar> = [" ", "\t", "\n", "\r"]
    static let scoreCountRefusal = FactExtractionError.invalidRequest("finder loop scores differ from the windows asked")

    /// The maximal runs of scalars outside space, tab, LF and CR.
    public static func words(text: String) -> [FactFinderLoopWord] {
        var words: [FactFinderLoopWord] = [], start: Int?, count = 0
        for scalar in text.unicodeScalars {
            if !cuts.contains(scalar) {
                start = start ?? count
            } else if let open = start {
                words.append(FactFinderLoopWord(start: open, end: count))
                start = nil
            }
            count += 1
        }
        if let start { words.append(FactFinderLoopWord(start: start, end: count)) }
        return words
    }

    /// The first wave: from word 0, each window the widest span from its
    /// start whose joined text holds at most `windowTokens` finder tokens (a
    /// single over-width word stays), each next start `stepWords` later,
    /// stopping at the window that reaches the last word.
    public static func firstWave(text: String, words: [FactFinderLoopWord], windowTokens: Int, stepWords: Int,
                                 finderTokens: (String) throws -> Int) throws -> [FactFinderLoopWindow] {
        let scalars = Array(text.unicodeScalars)
        let spanText = { (lo: Int, hi: Int) in Self.slice(scalars, words[lo].start, words[hi - 1].end) }
        var cum = [0]
        for index in words.indices { cum.append(try cum[index] + finderTokens(spanText(index, index + 1))) }
        var windows: [FactFinderLoopWindow] = [], start = 0
        while start < words.count {
            // The word counts' sum finds the end; past Int, every end is within reach.
            let (limit, overflow) = cum[start].addingReportingOverflow(windowTokens)
            var end = min(max(bisectRight(cum, overflow ? Int.max : limit) - 1, start + 1), words.count)
            // A tokenizer may count the joined text differently from its words.
            while end > start + 1, try finderTokens(spanText(start, end)) > windowTokens { end -= 1 }
            windows.append(FactFinderLoopWindow(lo: start, hi: end))
            if end == words.count { break }
            start += stepWords
        }
        return windows
    }

    /// The whole loop over `text`: words, the first wave, one `score` call
    /// for it, peaks, shrink, blocks, the left-out kinds' target counts, and
    /// the packing of every block whose kind is not left out.
    ///
    /// - Throws: the score-count refusal of `shrink`, for the first wave too;
    ///   or what a closure throws.
    public static func run(text: String, parameters: FactFinderLoopParameters, leftOutKinds: Set<String>,
                           score: ([FactFinderLoopWindow]) async throws -> [[String: Double]],
                           finderTokens: (String) throws -> Int,
                           inputTokens: (String, String) throws -> Int) async throws -> FactFinderLoopResult {
        let words = Self.words(text: text)
        let wave = try firstWave(text: text, words: words, windowTokens: parameters.windowTokens,
                                 stepWords: parameters.stepWords, finderTokens: finderTokens)
        let scores = try await score(wave)
        guard scores.count == wave.count else { throw scoreCountRefusal }
        let peaks = Self.peaks(scores: scores, parameters: parameters)
        let shrinks = try await shrink(peaks: peaks, windows: wave, parameters: parameters, score: score)
        let blocks = Self.blocks(words: words, shrinks: shrinks)
        return FactFinderLoopResult(words: words, firstWave: wave, peaks: peaks, shrink: shrinks, blocks: blocks,
            leftOut: blocks.filter { contains(leftOutKinds, $0.kind) }
                .reduce(into: [String: Int]()) { $0[$1.kind, default: 0] += $1.targets },
            payloads: try pack(text: text, blocks: blocks.filter { !contains(leftOutKinds, $0.kind) },
                               parameters: parameters, inputTokens: inputTokens))
    }

    // MARK: - Helpers

    static func slice(_ scalars: [Unicode.Scalar], _ start: Int, _ end: Int) -> String {
        var view = String.UnicodeScalarView()
        view.append(contentsOf: scalars[start..<end])
        return String(view)
    }

    /// Python's `bisect_right`: the first index whose value is above `target`.
    private static func bisectRight(_ values: [Int], _ target: Int) -> Int {
        var low = 0, high = values.count
        while low < high {
            let middle = (low + high) / 2
            if target < values[middle] { high = middle } else { low = middle + 1 }
        }
        return low
    }

    /// Whether `kinds` holds exactly `kind`'s scalars.
    private static func contains(_ kinds: Set<String>, _ kind: String) -> Bool {
        kinds.firstIndex(of: kind).map { kinds[$0].utf8.elementsEqual(kind.utf8) } ?? false
    }
}
