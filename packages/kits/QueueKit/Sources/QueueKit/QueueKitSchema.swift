// QueueKitSchema.swift
//
// The queue table's name and its PersistenceKit schema declaration.

import PersistenceKit

public let queueKitTableName = "queuekit_jobs"

public enum QueueKitSchema {
    public static let kitID = "QueueKit"
    public static let version = 1

    public static func declaration() -> SchemaDeclaration {
        let table = TableDeclaration(
            name: queueKitTableName,
            columns: [
                ColumnDeclaration(name: "id", type: .text),
                ColumnDeclaration(name: "stream_id", type: .text),
                ColumnDeclaration(name: "physical_time", type: .int),
                ColumnDeclaration(name: "logical_count", type: .int),
                ColumnDeclaration(name: "node_id", type: .int),
                ColumnDeclaration(name: "priority", type: .int,
                    defaultValue: .int(50)),
                ColumnDeclaration(name: "status", type: .text),
                ColumnDeclaration(name: "payload", type: .blob),
                ColumnDeclaration(name: "extensions", type: .text),
                ColumnDeclaration(name: "signal_status",
                    type: .text, nullable: true),
                ColumnDeclaration(name: "artifacts",
                    type: .text, nullable: true),
                ColumnDeclaration(name: "session_id",
                    type: .text, nullable: true),
            ],
            primaryKey: ["id"],
            appendOnly: false)  // MUST remain false: rows are updated in place (invariant 5 in the PersistenceKitBackend.swift header)
        let indices = [
            IndexDeclaration(
                name: "idx_queuekit_status",
                table: queueKitTableName,
                columns: ["status"]),
            IndexDeclaration(
                name: "idx_queuekit_claim_order",
                table: queueKitTableName,
                columns: ["status", "physical_time",
                          "logical_count", "node_id"]),
            IndexDeclaration(
                name: "idx_queuekit_stream",
                table: queueKitTableName,
                columns: ["stream_id", "status"]),
        ]
        return SchemaDeclaration(
            kitID: kitID, version: version,
            tables: [table], indices: indices)
    }
}
