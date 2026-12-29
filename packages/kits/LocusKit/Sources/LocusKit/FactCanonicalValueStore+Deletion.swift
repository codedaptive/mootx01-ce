import PersistenceKit

extension FactCanonicalValueStore {
    /// Deletes the canonical values of every fact a scrubbed source owns. Called
    /// only from `DrawerStore.expungeGated`'s scrub paths (the target and each
    /// lineage sibling), inside that expunge's transaction.
    static func deleteForSource(_ sourceID: String, rowStore: any RowStore) async throws {
        let facts = try await rowStore.query(table: "kg_facts",
            where: .idEq(Column(table: "kg_facts", name: "sourceDrawerID"), sourceID),
            orderBy: [], limit: nil, offset: nil)
        let ids = facts.compactMap { row -> TypedValue? in
            guard let storedSource = LocusID.storageText(row["sourceDrawerID"]),
                  LocusID.key(storedSource).utf8.elementsEqual(LocusID.key(sourceID).utf8),
                  case .text(let id)? = row["id"] else { return nil }
            return .text(id)
        }
        if !ids.isEmpty {
            // A source can carry more facts than one bound `IN` list holds, so
            // `deleteIn` splits the ids into statements of `InList.chunkSize`.
            _ = try await rowStore.deleteIn(table: "kg_fact_canonical_values",
                column: Column(table: "kg_fact_canonical_values", name: "fact_id"), values: ids)
        }
    }
}
