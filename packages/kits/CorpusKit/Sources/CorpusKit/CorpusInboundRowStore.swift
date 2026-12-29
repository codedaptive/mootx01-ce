import PersistenceKit

/// The row store of `CorpusInboundSyncStorage`: sync-tagged writes to
/// `chunks` and `corpus_erasures`, named in any ASCII letter case, apply the
/// inbound rules under the canonical name; every other call forwards to
/// `base`.
struct CorpusInboundRowStore: RowStore {
    let base: any RowStore
    /// The storage a direct (non-transaction) sync write opens its
    /// transaction on, so a rule's reads and its write commit together. Nil
    /// inside a block, which is already one transaction.
    let owner: (any Storage)?
    let storage: any Storage
    let transaction: (any StorageTransaction)?

    // MARK: Caller-initiated writes and reads (forwarded unchanged)

    func insert(table: String, values: [String: TypedValue]) async throws -> RowHandle {
        try await base.insert(table: table, values: values)
    }

    @discardableResult
    func upsert(table: String, values: [String: TypedValue],
                conflictColumns: [String]) async throws -> RowHandle {
        try await base.upsert(table: table, values: values, conflictColumns: conflictColumns)
    }

    @discardableResult
    func update(table: String, values: [String: TypedValue],
                where predicate: StoragePredicate) async throws -> Int {
        try await base.update(table: table, values: values, where: predicate)
    }

    @discardableResult
    func delete(table: String, where predicate: StoragePredicate) async throws -> Int {
        try await base.delete(table: table, where: predicate)
    }

    func query(table: String, where predicate: StoragePredicate?,
               orderBy: [OrderClause], limit: Int?, offset: Int?) async throws -> [StorageRow] {
        try await base.query(table: table, where: predicate, orderBy: orderBy, limit: limit, offset: offset)
    }

    func count(table: String, where predicate: StoragePredicate?) async throws -> Int {
        try await base.count(table: table, where: predicate)
    }

    func countGrouped(table: String, groupBy: GroupKey,
                      where predicate: StoragePredicate?) async throws -> [RowGroupCount] {
        try await base.countGrouped(table: table, groupBy: groupBy, where: predicate)
    }

    func querySkipCorrupt(table: String, where predicate: StoragePredicate?,
                          orderBy: [OrderClause], limit: Int?, offset: Int?,
                          columns: [String]?) async throws -> (rows: [StorageRow], skipped: Int) {
        try await base.querySkipCorrupt(table: table, where: predicate, orderBy: orderBy,
                                        limit: limit, offset: offset, columns: columns)
    }

    func query(table: String, where predicate: StoragePredicate?,
               orderBy: [OrderClause], limit: Int?, offset: Int?,
               columns: [String]?) async throws -> [StorageRow] {
        try await base.query(table: table, where: predicate, orderBy: orderBy,
                             limit: limit, offset: offset, columns: columns)
    }
}
