import PersistenceKit

extension PersistenceKitBackend {
    static var claimKeyOrder: [OrderClause] {
        [
            OrderClause(column: Self.col("physical_time")),
            OrderClause(column: Self.col("logical_count")),
            OrderClause(column: Self.col("node_id")),
        ]
    }
}
