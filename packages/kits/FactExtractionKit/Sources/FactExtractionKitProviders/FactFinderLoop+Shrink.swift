extension FactFinderLoop {
    /// Every peak's shrink, all driven together: each round asks `score`
    /// once for the live peaks' next spans, in peak order. Results are in
    /// peak order.
    ///
    /// - Throws: `invalidRequest("finder loop scores differ from the windows
    ///   asked")` when `score` returns another count than it was asked; or
    ///   what `score` throws.
    public static func shrink(peaks: [FactFinderLoopPeak], windows: [FactFinderLoopWindow],
                              parameters: FactFinderLoopParameters,
                              score: ([FactFinderLoopWindow]) async throws -> [[String: Double]]) async throws -> [FactFinderLoopShrink] {
        var states = peaks.map { ShrinkState(peak: $0, window: windows[$0.window], parameters: parameters) }
        var asked = states.indices.compactMap { index in states[index].proposal.map { (index, $0) } }
        while !asked.isEmpty {
            let answers = try await score(asked.map { $0.1 })
            guard answers.count == asked.count else { throw scoreCountRefusal }
            for ((index, window), answer) in zip(asked, answers) { states[index].answer(answer, to: window) }
            asked = asked.compactMap { index, _ in states[index].proposal.map { (index, $0) } }
        }
        return states.map(\.outcome)
    }

    /// One peak's shrink as it proceeds: the sides still to trim, the span
    /// kept so far and its score, and the spans asked.
    private struct ShrinkState {
        enum Side { case left, right }
        let peak: FactFinderLoopPeak
        let parameters: FactFinderLoopParameters
        var sides: [Side]
        var lo: Int, hi: Int, current: Double
        var asks: [FactFinderLoopAsk] = []

        init(peak: FactFinderLoopPeak, window: FactFinderLoopWindow, parameters: FactFinderLoopParameters) {
            self.peak = peak
            self.parameters = parameters
            switch parameters.shrinkSides {
            case .left: sides = [.left]
            case .right: sides = [.right]
            case .both: sides = [.left, .right]
            }
            lo = window.lo
            hi = window.hi
            current = peak.score
            dropExhaustedSides()
        }

        /// The next span to ask, or nil when the shrink is done.
        var proposal: FactFinderLoopWindow? {
            sides.first.map { side in
                side == .left ? FactFinderLoopWindow(lo: lo + parameters.trimWords, hi: hi)
                    : FactFinderLoopWindow(lo: lo, hi: hi - parameters.trimWords)
            }
        }

        var outcome: FactFinderLoopShrink {
            FactFinderLoopShrink(kind: peak.kind, window: peak.window, asks: asks,
                                 result: FactFinderLoopAsk(lo: lo, hi: hi, score: current))
        }

        /// Keeps `window` unless its score fell by at least `drop` from the
        /// baseline the drop rule names; a sharp drop ends the side.
        mutating func answer(_ scores: [String: Double], to window: FactFinderLoopWindow) {
            let score = FactFinderLoop.value(of: peak.kind, in: scores)
            asks.append(FactFinderLoopAsk(lo: window.lo, hi: window.hi, score: score))
            if (parameters.dropRule == .step ? current : peak.score) - score >= parameters.drop - FactFinderLoop.eps {
                sides.removeFirst()
            } else {
                lo = window.lo
                hi = window.hi
                current = score
            }
            dropExhaustedSides()
        }

        /// A trim that would leave no word ends the shrink, on either side.
        private mutating func dropExhaustedSides() {
            if parameters.trimWords >= hi - lo { sides = [] }
        }
    }
}
