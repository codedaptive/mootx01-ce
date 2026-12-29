/// The four gated tables, in the order `VerificationCounts` reports them.
private let gatedTables = ["drawers", "kg_facts", "tunnels", "recall_trace"]

/// The SQL that creates the four gated tables and fills them with `rows` rows each, in the order
/// drawers, kg_facts, tunnels, recall_trace.
public func gatedTablesSQL(rows: [Int]) -> String {
    var sql = ""
    for (table, count) in zip(gatedTables, rows) {
        sql += "CREATE TABLE \(table) (id TEXT PRIMARY KEY);"
        for i in 0..<count {
            sql += "INSERT INTO \(table) VALUES ('\(table)-\(i)');"
        }
    }
    return sql
}
