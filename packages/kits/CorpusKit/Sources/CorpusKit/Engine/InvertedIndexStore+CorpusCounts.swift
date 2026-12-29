import PersistenceKit

extension InvertedIndexStore {
    func liveCounts() async throws -> KeywordCorpusCounts {
        if let counts { return counts }
        let started = openWrites == 0 ? finishedSessions : nil
        let rows = storage.rowStore
        let documents = try await rows.count(table: "iix_doclens", where: nil)
        let postings = try await rows.count(table: "iix_termfreqs", where: nil)
        let lengths = try await rows.query(table: "iix_doclens", where: nil, orderBy: [],
                                           limit: nil, offset: nil, columns: ["length"])
        let totalLength = lengths.reduce(into: 0) { total, row in
            if case .int(let length) = row["length"] { total += Int(length) }
        }
        let terms = try await rows.query(table: "iix_termfreqs", where: nil, orderBy: [],
                                         limit: nil, offset: nil, columns: ["term"])
        let distinct = terms.reduce(into: Set<String>()) { values, row in
            if case .text(let term) = row["term"] { values.insert(term) }
        }
        let result = KeywordCorpusCounts(documents: documents, totalLength: totalLength,
                                         postings: postings, distinctTerms: distinct.count)
        if openWrites == 0, started == finishedSessions { counts = result }
        return result
    }
}
