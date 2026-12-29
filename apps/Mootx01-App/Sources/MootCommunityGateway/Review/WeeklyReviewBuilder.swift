import Foundation
import AriaMCPWire
import ServingLib

// MARK: - WeeklyReviewBuilder

/// The week's housekeeping: what is fading, how the estate's shape shifted, what
/// contradicts, and what is retire-ready.
///
/// The duplicate facet has no answering surface: the cohesion lens finds
/// odd-ones-out (the opposite of duplicates), and `moot_distill` distills
/// individual memories rather than detecting redundant pairs — and mutates the
/// estate besides, which this module never does. That facet is reported as a
/// named gap section rather than a near-miss mapping. Closing it needs a
/// read-only similarity surface in the substrate.
public struct WeeklyReviewBuilder: ReviewBuilder {
    public let kind = ReviewKind.weekly
    public let configuration: ReviewConfiguration
    public let schedule: ReviewSchedule

    /// AriaV2FactSearchRequest.maximumLimit in AriaV2KnowledgeJournal.swift is
    /// 500. Broad substring searches need the producer's full bounded result set
    /// before unmatched lens objects are left without a record id.
    private static let factResolutionLimit: Int64 = 500

    /// UI copy is resolved by the view, just like the section-title keys.
    static let unresolvedConflictingFactsNotice = "review.notice.unresolvedConflictingFacts"

    /// Notice text for the duplicate facet. Substrate-capability prose, not UI
    /// copy — it names the missing surface so a consumer can report it honestly.
    static let duplicateGapNotice = """
        No read-only duplicate-detection surface exists yet: moot_lens_cohesion \
        reports lexical outliers (the opposite of duplicates) and moot_distill \
        distills single memories rather than finding redundant pairs, besides \
        mutating the estate, which reviews never do.
        """

    public init(
        configuration: ReviewConfiguration = ReviewConfiguration(),
        schedule: ReviewSchedule = ReviewSchedule()
    ) {
        self.configuration = configuration
        self.schedule = schedule
    }

    public func build(now: Date, reader: any ReviewSurfaceReading) async -> ReviewReport {
        let window = schedule.window(for: kind, now: now)
        // Stale = categories whose recent attention share is BELOW their historical
        // share. Negative momentum is the theme_weather lens's own reading of
        // fading attention; nothing is recomputed here.
        let fading = await section(
            id: "fading", title: "review.section.fading",
            surface: .themeWeather, arguments: themeWeatherArguments, reader: reader,
            keep: { ($0.magnitude ?? 0) < 0 },
            keepDescription: "fading (negative momentum)",
            parseResponse: ReviewLineParsing.themeWeather)
        let drift = await section(
            id: "drift", title: "review.section.drift",
            surface: .drift,
            arguments: driftArguments(splitAt: schedule.splitInstant(for: window)),
            reader: reader,
            parseResponse: ReviewLineParsing.drift)
        // One contradiction-lens call feeds both remaining sections: the response
        // carries the tunnel block AND the conflicting-fact block, and the lens is
        // the most expensive read here (full tunnel walk + KG scan).
        let contradictionResponse = await reader.call(
            .contradiction, arguments: contradictionArguments)
        let contradicted = section(
            id: "contradicted", title: "review.section.contradicted",
            surface: .contradiction, arguments: contradictionArguments,
            response: contradictionResponse,
            parseResponse: ReviewLineParsing.contradictionTunnels)
        // Retire-ready groups need fact-search rows to supply real mutation ids.
        // Settled with moot_retire_fact, by the user, in a view — never here.
        let retireReady = await retireReadySection(
            response: contradictionResponse, reader: reader)
        let duplicates = gapSection(
            id: "duplicates", title: "review.section.duplicates",
            gap: Self.duplicateGapNotice)
        return ReviewReport(
            kind: kind, generatedAt: now, window: window,
            sections: [fading, drift, contradicted, retireReady, duplicates])
    }

    /// Resolve groups sequentially so call order and partial/refused results stay
    /// deterministic. Each search uses the producer's maximum limit; unresolved
    /// lens objects remain visible without an id and carry a section warning,
    /// so the UI cannot silently withhold Retire or offer it for a fabricated id.
    private func retireReadySection(
        response: ReviewToolResponse, reader: any ReviewSurfaceReading
    ) async -> ReviewSection {
        let context = ReviewProvenanceContext(
            surface: .contradiction,
            arguments: ReviewProvenance.renderArguments(contradictionArguments))
        var items: [ReviewItem] = []
        if !response.isError {
            for group in ReviewLineParsing.conflictingFactGroups(response) {
                // The lens lowercases its keys, but fact_search's subject and
                // predicate selectors require exact case (AriaV2KnowledgeJournal.swift).
                // Query matches case-folded substrings; the decoder then enforces
                // full case-insensitive equality of both keys and object membership.
                let arguments: [String: JSONValue] = [
                    "query": .string(group.subject), "limit": .integer(Self.factResolutionLimit),
                ]
                let facts = await reader.call(.factSearch, arguments: arguments)
                let factContext = ReviewProvenanceContext(
                    surface: .factSearch,
                    arguments: ReviewProvenance.renderArguments(arguments))
                items += ReviewLineParsing.conflictingFacts(
                    group, context, facts: facts, factContext: factContext,
                    itemOffset: items.count)
            }
        }
        let result = section(
            id: "retire-ready", title: "review.section.retireReady",
            surface: .contradiction, arguments: contradictionArguments,
            response: response, parseResponse: { _, _ in items })
        guard result.items.contains(where: { $0.subjectID == nil }) else { return result }
        return ReviewSection(
            id: result.id, title: result.title, items: result.items,
            notice: Self.unresolvedConflictingFactsNotice)
    }
}
