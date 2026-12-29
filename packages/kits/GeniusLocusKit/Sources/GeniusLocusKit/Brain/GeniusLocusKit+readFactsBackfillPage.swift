import Foundation
import LocusKit

extension GeniusLocusKit {
    func readFactsBackfillPage(_ estate: LocusKit.Estate, after cursor: String?) async throws -> FactsBackfillRan {
        let pageSize = Self.factsBackfillPageSize
        let page = try await estate.activeDrawersAfter(id: cursor, limit: pageSize)
        let owing = page.filter { $0.sscFacts == nil && !$0.content.isEmpty }
        let facts = await Self.sscFacts(forContents: owing.map(\.content), cap: ProcessInfo.processInfo.activeProcessorCount)
        return FactsBackfillRan(
            facts: zip(owing, facts).compactMap { drawer, value in
                value.map { (id: drawer.id, facts: $0) }
            },
            read: page.count,
            next: page.count < pageSize ? nil : page.last?.id)
    }

    private static func sscFacts(forContents contents: [String], cap: Int) async -> [String?] {
        var results = [String?](repeating: nil, count: contents.count)
        var start = 0
        while start < contents.count {
            let end = min(start + cap, contents.count)
            await withTaskGroup(of: (Int, String?).self) { group in
                for i in start..<end {
                    let content = contents[i]
                    group.addTask { (i, EnrichmentStage.facts(forContent: content)) }
                }
                for await (i, value) in group {
                    results[i] = value
                }
            }
            start = end
        }
        return results
    }
}
