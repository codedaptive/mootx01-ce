// PostgreSQLSchemaEmitter+AppendOnly.swift
//
// PostgreSQLSchemaEmitter append-only trigger DDL.

import Foundation
import PersistenceKit

extension PostgreSQLSchemaEmitter {
    static let appendOnlyFunctionBody = """

    BEGIN
      RAISE EXCEPTION 'table % is append-only', TG_TABLE_NAME;
    END;

    """

    static let appendOnlyFunctionSQL = """
    CREATE OR REPLACE FUNCTION "_storagekit_reject_mutation"()
    RETURNS trigger AS $$\(appendOnlyFunctionBody)$$ LANGUAGE plpgsql
    """

    /// Per-table BEFORE UPDATE OR DELETE trigger statements that
    /// make a table append-only. PostgreSQL has no
    /// CREATE TRIGGER IF NOT EXISTS, so each trigger is dropped
    /// first for idempotence. Returns an empty array for tables
    /// that are not append-only.
    static func appendOnlyTriggerStatements(_ table: TableDeclaration) -> [String] {
        guard table.appendOnly else { return [] }
        let t = table.name
        let name = "trg_\(t)_append_only"
        return [
            "DROP TRIGGER IF EXISTS \(SQLQuoting.identifier(name)) ON \(SQLQuoting.identifier(t))",
            """
            CREATE TRIGGER \(SQLQuoting.identifier(name))
            BEFORE UPDATE OR DELETE ON \(SQLQuoting.identifier(t))
            FOR EACH ROW EXECUTE FUNCTION "_storagekit_reject_mutation"()
            """
        ]
    }
}
