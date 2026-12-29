import Foundation

extension ComposedRecallOperators {
    // MARK: threshold

    /// Apply `ops` in order, each keeping a subset of the units the previous
    /// op kept; the order of the units never changes. `timeWindow` and
    /// `lastUnits` compare `asOf` and unit last times in whole epoch seconds.
    ///
    /// - Throws: `ComposedRecallError.absentColumn` when a score op names a
    ///   column some unit does not carry; `.timeWindowWithoutAsOf` for a
    ///   `timeWindow` op with no `asOf`.
    public static func threshold(_ units: [ComposedUnit], ops: [UnitThreshold], asOf: Date?) throws -> [ComposedUnit] {
        var kept = units
        for op in ops {
            switch op {
            case .floor(let signal, let value):
                let scores = try column(kept, signal)
                kept = kept.indices.filter { scores[$0] >= value }.map { kept[$0] }
            case .topN(let signal, let n):
                let scores = try column(kept, signal)
                let ranked = kept.indices.sorted { a, b in
                    if scores[a] != scores[b] { return scores[a] > scores[b] }
                    return tieBefore(kept, a, b)
                }
                let keep = Set(ranked.prefix(Swift.max(0, n)))
                kept = kept.indices.filter { keep.contains($0) }.map { kept[$0] }
            case .topBand(let signal, let fraction):
                let scores = try column(kept, signal)
                guard let best = scores.max() else { continue }
                kept = kept.indices.filter { scores[$0] >= fraction * best }.map { kept[$0] }
            case .timeWindow(let seconds):
                guard let asOf else { throw ComposedRecallError.timeWindowWithoutAsOf }
                kept = kept.filter { unit in
                    let age = wholeSeconds(asOf) - wholeSeconds(unit.lastTime)
                    return age >= 0 && age <= Double(seconds)
                }
            case .lastUnits(let k):
                let ranked = kept.indices.sorted { a, b in
                    let ta = wholeSeconds(kept[a].lastTime), tb = wholeSeconds(kept[b].lastTime)
                    if ta != tb { return ta > tb }
                    return tieBefore(kept, a, b)
                }
                let keep = Set(ranked.prefix(Swift.max(0, k)))
                kept = kept.indices.filter { keep.contains($0) }.map { kept[$0] }
            }
        }
        return kept
    }

    /// The `signal` column of every unit, or a refusal naming the signal
    /// when any unit lacks it.
    static func column(_ units: [ComposedUnit], _ signal: ScoreSignal) throws -> [Double] {
        try units.map { unit in
            guard let score = unit.scores[signal.rawValue] else {
                throw ComposedRecallError.absentColumn(signal: signal)
            }
            return score
        }
    }

    /// The threshold tie order: first member id ascending, then position.
    static func tieBefore(_ units: [ComposedUnit], _ a: Int, _ b: Int) -> Bool {
        let ia = units[a].members.first?.id ?? "", ib = units[b].members.first?.id ?? ""
        if ia != ib { return idPrecedes(ia, ib) }
        return a < b
    }
}
