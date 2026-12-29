import PersistenceKit

extension DerivationStore {
    /// One page of acceptance pointers in pointer-ID order after `afterID`,
    /// with the work-key digest of each pointer whose result row is gone.
    /// `last` is the page's last pointer ID, nil once the scan has passed the
    /// final pointer.
    public func danglingAcceptances(after afterID: String?, limit: Int) async throws -> (dangling: [String], last: String?) {
        let predicate: StoragePredicate? = afterID.map { .gt(Column(table: "derivation_acceptance", name: "id"), .text($0)) }
        let pointers = try await storage.rowStore.query(table: "derivation_acceptance", where: predicate,
            orderBy: [OrderClause(column: Column(table: "derivation_acceptance", name: "id"), direction: .ascending)],
            limit: max(1, limit), offset: nil)
        let named = pointers.compactMap { Self.text($0, "result_id") }
        let present = named.isEmpty ? [] : Set(try await storage.rowStore.query(table: "derivation_results",
            where: .in(Column(table: "derivation_results", name: "id"), named.map { .text($0) }),
            orderBy: [], limit: nil, offset: nil).compactMap { Self.text($0, "id") })
        let dangling = pointers.compactMap { pointer -> String? in
            guard let resultID = Self.text(pointer, "result_id"), !present.contains(resultID) else { return nil }
            return Self.text(pointer, "work_key_digest")
        }
        return (dangling, pointers.count < max(1, limit) ? nil : pointers.last.flatMap { Self.text($0, "id") })
    }
}
