import PersistenceKit

extension InvertedIndexStore {
    static func priorLength(itemID: String, rows: any RowStore) async throws -> Int? {
        let result = try await rows.query(
            table: "iix_doclens", where: .eq(Column(table: "iix_doclens", name: "item_id"), .text(itemID)),
            orderBy: [], limit: 1, offset: nil, columns: ["length"])
        guard case .int(let length) = result.first?["length"] else { return nil }
        return Int(length)
    }

    static func countsDelta(itemID: String, prior: Set<String>, oldLength: Int?,
                            next: Set<String>, length: Int, rows: any RowStore,
                            added: Set<String> = [], removed: [String: [TypedValue]] = [:]
    ) async throws -> KeywordCorpusCounts {
        var distinct = 0
        let item = Column(table: "iix_termfreqs", name: "item_id")
        for term in prior.symmetricDifference(next) where !added.contains(term) {
            let otherItems = removed[term].map { StoragePredicate.not(.in(item, $0 + [.text(itemID)])) }
                ?? .neq(item, .text(itemID))
            let others = try await rows.query(
                table: "iix_termfreqs", where: .and([
                    .eq(Column(table: "iix_termfreqs", name: "term"), .text(term)),
                    otherItems
                ]), orderBy: [], limit: 1, offset: nil, columns: ["item_id"])
            if others.isEmpty { distinct += next.contains(term) ? 1 : -1 }
        }
        return KeywordCorpusCounts(documents: (next.isEmpty ? 0 : 1) - (oldLength == nil ? 0 : 1),
                                   totalLength: length - (oldLength ?? 0), postings: next.count - prior.count,
                                   distinctTerms: distinct)
    }
}
