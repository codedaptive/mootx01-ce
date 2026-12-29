@preconcurrency import PostgresNIO

extension PostgreSQLBackend {
    static let auditPackedLayoutRefusal =
        "the PostgreSQL audit table _storagekit_audit has the hlc_packed audit layout; "
        + "run `mootx01 upgrade` to convert it (PERSISTENCEKIT_SPEC B-10)"

    package func auditTableIsPacked(connection conn: PostgresConnection) async throws -> Bool {
        let probe = try await conn.executeParameterized("""
            SELECT 1 FROM information_schema.columns WHERE table_schema = current_schema()
            AND table_name = '_storagekit_audit' AND column_name = 'hlc_packed'
            """, bindings: [], logger: logger)
        var packed = false
        for try await _ in probe { packed = true }
        return packed
    }
}
