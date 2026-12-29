import PersistenceKit

extension InvertedIndexStore {
    public func open() async throws {
        for table in ["iix_doclens", "iix_termfreqs"] {
            _ = try await storage.rowStore.query(table: table, where: nil, orderBy: [], limit: 1, offset: nil)
        }
    }

    nonisolated func loadTermFreqsTransient(
        from rows: (any RowStore)? = nil, afterPage: @Sendable () async throws -> Void = {}
    ) async throws -> BM25Weighting.TermFreqTable {
        var tf: BM25Weighting.TermFreqTable = [:]
        try await Self.walkPages(rows ?? storage.rowStore, table: "iix_termfreqs", afterPage: afterPage) { row in
            guard case .text(let term) = row["term"],
                  case .text(let itemID) = row["item_id"],
                  case .int(let freq) = row["freq"] else { return }
            tf[term, default: [:]][itemID] = Int(freq)
        }
        return tf
    }

    nonisolated func loadDocLengthsTransient(
        from rows: (any RowStore)? = nil, afterPage: @Sendable () async throws -> Void = {}
    ) async throws -> [String: Int] {
        var lengths = [String: Int]()
        try await Self.walkPages(rows ?? storage.rowStore, table: "iix_doclens", afterPage: afterPage) { row in
            guard case .text(let itemID) = row["item_id"],
                  case .int(let length) = row["length"] else { return }
            lengths[itemID] = Int(length)
        }
        return lengths
    }

    private static func walkPages(
        _ rows: any RowStore, table: String, afterPage: @Sendable () async throws -> Void,
        consume: (StorageRow) -> Void
    ) async throws {
        let pageSize = 50_000
        let term = Column(table: table, name: "term")
        let item = Column(table: table, name: "item_id")
        let composite = table == "iix_termfreqs"
        let order = (composite ? [term, item] : [item]).map { OrderClause(column: $0) }
        var predicate: StoragePredicate?
        while true {
            let page = try await rows.query(
                table: table, where: predicate, orderBy: order, limit: pageSize, offset: nil)
            try await afterPage()
            page.forEach(consume)
            guard page.count == pageSize, let last = page.last, let id = last["item_id"] else { return }
            if composite, let key = last["term"] {
                predicate = .or([.gt(term, key), .and([.eq(term, key), .gt(item, id)])])
            } else {
                predicate = .gt(item, id)
            }
        }
    }
}
