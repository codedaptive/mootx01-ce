import Foundation

/// The finder router (contract C16 v3): every
/// variant scores every (record, template); the trusted variant and the
/// alternatives vote; each candidate lands in at most one bin; the send list
/// fills bin 1, 2, 3 up to the ceiling. Integer math only. The shared fixture
/// is `Tests/Conformance/kgf_router_parity_v2.json`. The Rust twin is
/// `route_record` in `rust/src/fact_router.rs`.
public enum FactFinderRouter {
    /// Bin and sort value of one candidate, or nil when it is not sent.
    ///
    /// Bin 1: the trusted variant and some alternative agree (bins: both at
    /// their cut bytes, ordered by the trusted byte; curves: the `L` rule,
    /// ordered by the best `L_t + L_a`). Bin 2: the trusted vote passes alone.
    /// Bin 3: some alternative passes alone (bins: ordered by its margin over
    /// its cut, so alternatives on different scales rank fairly; curves: by
    /// its `L`). The highest bin a candidate qualifies for is its only bin; a
    /// template outside the group is not a candidate. In bins mode a template
    /// with a level rule (`FactRouterGroup.levelRules`) is decided by the rule
    /// instead of the cut bytes: the strong variant at `tA`, the weak variants
    /// it names at their `tB`, and bin 3 only when the strong byte is at least
    /// `bA`; a variant the rule does not name never counts. A rule with no
    /// weak variant ("A alone", `bA == tA`) gives bin 2 at `A >= tA`, else no
    /// candidate.
    public static func bin(template: String, bytes: [String: UInt8], group: FactRouterGroup,
                           mode: FactRouterThresholdMode) -> (bin: Int, sort: Int)? {
        // A template outside the group is never a candidate (the group's own templates all have a trusted
        // variant, a cut and, when the group has curves, a table, by `FactRouterGroup`'s validation).
        guard let trusted = group.trusted[template] else { return nil }
        let alternatives = group.variants.filter { $0 != trusted }
        let st = bytes[trusted] ?? 0
        switch mode {
        case .bins:
            // A level rule replaces the template's cut: accept at A >= tA, or at A >= bA with a weak variant at
            // its tB. The bins and their order are the cut's, so a rule naming the trusted variant at its cut,
            // bA 0 and every alternative at its cut routes exactly as the cut does. A rule with no weak variant
            // ("A alone", bA == tA) has no margin: bin 2 at A >= tA, else no candidate.
            if let rule = group.levelRules[template] {
                let a = bytes[rule.strong] ?? 0
                let margins = rule.tB.compactMap { variant, tB -> Int? in
                    let b = bytes[variant] ?? 0
                    return b >= tB ? Int(b) - Int(tB) : nil
                }
                if a >= rule.tA { return margins.isEmpty ? (2, Int(a)) : (1, Int(a)) }
                return a >= rule.bA ? margins.max().map { (3, $0) } : nil
            }
            let cut = { (variant: String) in group.cutBytes[variant]![template]! }
            let trustedPasses = st >= cut(trusted)
            let margins = alternatives.compactMap { a -> Int? in
                let sa = bytes[a] ?? 0
                return sa >= cut(a) ? Int(sa) - Int(cut(a)) : nil
            }
            if trustedPasses { return margins.isEmpty ? (2, Int(st)) : (1, Int(st)) }
            return margins.max().map { (3, $0) }
        case .curves:
            // A group without curves never routes in curves mode: `FactRouterConfig` refuses that
            // pairing, and a caller building a group by hand gets no candidates rather than a trap.
            guard let curves = group.curves else { return nil }
            let l = { (variant: String, byte: UInt8) in Int(curves.tables[variant]![template]![Int(byte)]) }
            let lt = l(trusted, st)
            let agreements = alternatives.compactMap { a -> Int? in
                let la = l(a, bytes[a] ?? 0)
                return lt >= curves.kFloor && la >= curves.kFloor && lt + la >= curves.k ? lt + la : nil
            }
            if let best = agreements.max() { return (1, best) }
            if lt >= curves.k { return (2, lt) }
            return alternatives.map { l($0, bytes[$0] ?? 0) }.filter { $0 >= curves.k }.max().map { (3, $0) }
        }
    }

    /// A record's score bytes and trusted spans from its spans' calibrated
    /// probabilities: per (variant, template) the byte of the highest
    /// probability over the spans, and per template the index of the span
    /// where the trusted variant's probability is highest (the first on ties)
    /// with that probability. A span that does not score a template is
    /// skipped for it.
    ///
    /// - Parameter probabilities: variant → per span (record order) →
    ///   template → probability, finite in 0...1 (the caller checks).
    public static func recordBytes(probabilities: [String: [[String: Double]]], group: FactRouterGroup)
        -> (bytes: [String: [String: UInt8]], trustedSpans: [String: Int], trustedProbabilities: [String: Double]) {
        var bytes: [String: [String: UInt8]] = [:], spans: [String: Int] = [:], trustedP: [String: Double] = [:]
        for variant in group.variants {
            guard let perSpan = probabilities[variant] else { continue }
            var best: [String: (index: Int, p: Double)] = [:]
            for (index, byTemplate) in perSpan.enumerated() {
                for (template, p) in byTemplate where best[template].map({ p > $0.p }) ?? true {
                    best[template] = (index, p)
                }
            }
            bytes[variant] = best.mapValues { FactSignalQuant.byte($0.p) }
            for (template, value) in best where group.trusted[template] == variant {
                spans[template] = value.index; trustedP[template] = value.p
            }
        }
        return (bytes, spans, trustedP)
    }

    /// One record's routing in `group`.
    ///
    /// - Parameters:
    ///   - bytes: variant → template → the record's score byte (the byte of the
    ///     variant's highest probability over the record's spans). The
    ///     templates scored are the keys any variant gives; a variant missing a
    ///     scored template scores 0 for it.
    ///   - trustedSpans: template → the trusted variant's best span index.
    ///   - ceiling: at most this many templates are sent.
    public static func route(bytes: [String: [String: UInt8]], trustedSpans: [String: Int] = [:],
                             group: FactRouterGroup, mode: FactRouterThresholdMode, ceiling: Int) -> FactRouterOutput {
        let scored = Set(bytes.values.flatMap(\.keys)).filter { group.trusted[$0] != nil }
        var bins: [String: Int?] = [:]
        var candidates: [(index: Int, routed: FactRoutedTemplate)] = []
        for (index, template) in group.templates.enumerated() where scored.contains(template) {
            let byVariant = Dictionary(uniqueKeysWithValues: group.variants.map { ($0, bytes[$0]?[template] ?? 0) })
            if let (bin, sort) = bin(template: template, bytes: byVariant, group: group, mode: mode) {
                bins[template] = .some(bin)
                candidates.append((index, FactRoutedTemplate(template: template, bin: bin, sort: sort,
                                                             trustedSpan: trustedSpans[template])))
            } else { bins[template] = .some(nil) }
        }
        let ordered = candidates.sorted {
            if $0.routed.bin != $1.routed.bin { return $0.routed.bin < $1.routed.bin }
            if $0.routed.sort != $1.routed.sort { return $0.routed.sort > $1.routed.sort }
            return $0.index < $1.index
        }.prefix(max(0, ceiling))
        var bitmaps: [Int64] = [0, 0, 0]
        for (index, routed) in ordered { bitmaps[routed.bin - 1] |= Int64(1) << Int64(index) }
        return FactRouterOutput(bins: bins, send: ordered.map(\.routed), bitmaps: bitmaps)
    }
}
