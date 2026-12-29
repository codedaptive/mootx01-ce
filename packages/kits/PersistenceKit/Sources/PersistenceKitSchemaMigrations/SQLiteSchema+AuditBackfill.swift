import PersistenceKitSQLite

extension SQLiteSchema {
    static let auditDropPackedIndexesSQL = [
        "DROP INDEX IF EXISTS \"_storagekit_audit_row_hlc\"",
        "DROP INDEX IF EXISTS \"_storagekit_audit_hlc\"",
    ]

    static let auditBackfillFullHLCSQL = """
    UPDATE "_storagekit_audit"
    SET \(auditPackedHLCSetSQL)
    WHERE "physical_time" = 0 AND "hlc" != 0
    """

    static let auditPackedHLCSetSQL = """
    "physical_time" = ("hlc" & 0xFFFFFFFFFF),
        "logical_count" = (("hlc" >> 40) & 0xFFFF),
        "node_id" = CASE WHEN (("hlc" >> 56) & 0xFF) >= 128
                         THEN (("hlc" >> 56) & 0xFF) - 256
                         ELSE (("hlc" >> 56) & 0xFF) END
    """
}
