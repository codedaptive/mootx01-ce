import Foundation
import GeniusLocusKit
import LocusKit
import NeuronKit

extension ShapedRecall {
    public static let assistedPresetNames: Set<String> = ["routed", "topic_routed", "lexicon_expanded"]

    public func runAssisted(query: String, preset: String, scope: SignalScope,
                            filter: LocusKit.Filter, limit: Int, frontierK: Int? = nil,
                            now: Date,
                            estate: EstateHandle, kit: GeniusLocusKit) async throws
        -> (output: Output, receipt: AssistedRecallReceipt) {
        try await runAssisted(query: query, preset: preset, scope: scope, filter: filter,
                              limit: limit, frontierK: frontierK, now: now,
                              estate: estate, reads: kit)
    }

    /// Runs assisted recall through the supplied reads; the public entry
    /// passes the GeniusLocusKit actor.
    func runAssisted(query: String, preset: String, scope: SignalScope,
                     filter: LocusKit.Filter, limit: Int, frontierK: Int? = nil,
                     now: Date,
                     estate: EstateHandle, reads: some RecipeEstateReads) async throws
        -> (output: Output, receipt: AssistedRecallReceipt) {
        let pool = min(256, max(limit, 64))
        var selected: SignalReadResult?
        var expanded = query
        if preset == "lexicon_expanded" {
            var terms = Set<String>()
            for seed in Set(query.split(whereSeparator: \.isWhitespace).map(String.init)).sorted().prefix(8) {
                let read = try? await reads.querySignal(estate, .init(query: seed,
                    signal: .init(kind: .lexicon, model: "ppmi", scope: scope), mode: "only",
                    filter: filter, limit: 32, budget: 32))
                if let read, read.readReceipt.availability == "available" {
                    if let previous = selected, previous.readReceipt.generation != read.readReceipt.generation {
                        selected = nil; terms.removeAll(); break
                    }
                    selected = read
                    for item in read.items { terms.insert(item.content) }
                }
            }
            var added = 0
            var bytes = 0
            let original = Set(query.split(whereSeparator: \.isWhitespace).map(String.init))
            for term in terms.sorted() where !original.contains(term) {
                let size = term.utf8.count + 1
                guard added < 8, bytes + size <= 256 else { continue }
                expanded += " " + term; added += 1; bytes += size
            }
        } else {
            let signal = SignalSelector(kind: preset == "topic_routed" ? .topic : .centroid,
                model: preset == "topic_routed" ? "nmf" : "arctic", scope: scope)
            selected = try? await reads.querySignal(estate, .init(query: query, signal: signal,
                mode: "only", filter: filter, limit: 3, budget: frontierK.map { min(256, max(1, $0)) }))
        }
        let available = selected?.readReceipt.availability == "available"
        let base = try await runReading(input: .init(query: expanded, preset: "balanced", filter: filter,
            limit: available ? pool : limit, now: now, frontierK: frontierK), estate: estate, reads: reads)
        var matches = base.matches
        if available, preset != "lexicon_expanded", let selected {
            var ranks: [String: Int] = [:]
            for (rank, item) in selected.items.prefix(3).enumerated() {
                let ids = item.topic?.memberSourceIDs ?? item.container?.representativeSources.map(\.id) ?? []
                for id in ids { ranks[id] = min(ranks[id] ?? rank, rank) }
            }
            matches = base.matches.enumerated().map { index, source in
                let boost = ranks[source.id].map { 0.35 / Double(61 + $0) } ?? 0
                return PreciseMatch(id: source.id, room: source.room, content: source.content,
                    score: 1 / Double(61 + index) + boost, eventTime: nil, spanHit: source.spanHit)
            }.sorted { $0.score == $1.score ? $0.id < $1.id : $0.score > $1.score }
        }
        return (Output(matches: Array(matches.prefix(max(0, limit))), appliedPreset: preset),
            AssistedRecallReceipt(preset: preset, status: available ? "applied" : "unavailable",
                fallback: available ? "none" : "balanced", readReceipt: selected?.readReceipt))
    }
}
