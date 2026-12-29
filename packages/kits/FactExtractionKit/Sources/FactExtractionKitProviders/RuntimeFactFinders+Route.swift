import FactExtractionKit

extension RuntimeFactFinders {
    /// The record's entries from every member's pass (the type's summary):
    /// `routeExplained`'s entries.
    public func route(spans: [String], passes: [FactSelectorPass]) throws -> [FactRoutedFinding] {
        try routeExplained(spans: spans, passes: passes).entries
    }

    /// The route (the type's summary) with each finder's variant
    /// probabilities and router output, in finder order.
    ///
    /// - Throws: `FactExtractionError.invalidRequest("selector pass contract
    ///   mismatch")` when the passes are not one probability pass per member
    ///   over every span.
    public func routeExplained(spans: [String], passes: [FactSelectorPass]) throws -> FactRouteExplanation {
        guard passes.count == members.count else { throw FactExtractionError.invalidRequest("selector pass contract mismatch") }
        var bySeed: [String: [[String: Double]]] = [:]
        for (member, pass) in zip(members, passes) {
            guard case .probabilities(let values) = pass, values.count == spans.count
            else { throw FactExtractionError.invalidRequest("selector pass contract mismatch") }
            bySeed[member.seed.name] = values
        }
        var routed: [FactRoutedFinding] = [], groups: [FactRouteGroupDetail] = []
        for finder in package.finders {
            var variants: [String: [[String: Double]]] = [:]
            for variant in finder.variants {
                // The seed mean, summed in seed order as the lab sums it (p2_router `variant_probs`).
                variants[variant.id] = spans.indices.map { index in
                    Dictionary(uniqueKeysWithValues: finder.labels.map { template in
                        var sum = 0.0
                        for seed in variant.seeds { sum += bySeed[seed.name]![index][template]! }
                        return (template, sum / Double(variant.seeds.count))
                    })
                }
            }
            let record = FactFinderRouter.recordBytes(probabilities: variants, group: finder.router)
            let output = FactFinderRouter.route(bytes: record.bytes, trustedSpans: record.trustedSpans,
                group: finder.router, mode: package.router.mode, ceiling: package.router.ceiling)
            for sent in output.send {
                guard let span = sent.trustedSpan else { throw FactExtractionError.invalidRequest("selector pass contract mismatch") }
                routed.append(FactRoutedFinding(span: span,
                    finding: FactTemplateFinding(template: sent.template, confidence: record.trustedProbabilities[sent.template]!)))
            }
            groups.append(FactRouteGroupDetail(finder: finder.name, variantProbabilities: variants, output: output))
        }
        return FactRouteExplanation(entries: routed, groups: groups)
    }
}
