import PersistenceKit

extension InvertedIndexStore {
    static func priorTerms(itemID: String, rows: any RowStore) async throws -> [String] {
        let oldRows = try await rows.query(
            table: "iix_termfreqs",
            where: .eq(Column(table: "iix_termfreqs", name: "item_id"), .text(itemID)),
            orderBy: [], limit: nil, offset: nil)
        return oldRows.compactMap { row in
            guard case .text(let term) = row["term"] else { return nil }
            return term
        }
    }
}
