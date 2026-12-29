// RowOpCall.swift: the (table, operation) pair ExpungeFenceProbe records and refuses, for the CloudKit expunge fence suite.

/// The (table, operation) pair `ExpungeFenceProbe` records and refuses.
enum RowOpCall {
    /// One row operation of `RowStore`; the sync-tagged variants are their own case.
    enum Op: Sendable {
        case insert, upsert, update, delete, query, count, insertSync, upsertSync, deleteSync
    }

    struct Call: Hashable, Sendable {
        let table: String
        let op: Op
    }
}
