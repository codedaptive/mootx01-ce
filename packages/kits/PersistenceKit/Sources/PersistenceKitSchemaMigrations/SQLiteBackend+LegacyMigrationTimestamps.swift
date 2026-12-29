import Foundation
import PersistenceKit
import PersistenceKitSQLite

extension SQLiteBackend {
    func normalizeLegacyMigrationTimestamps(now: Date) throws {
        let stmt = try connection.prepare("""
            UPDATE "_storagekit_migrations"
            SET "applied_at" = CASE
                WHEN typeof("applied_at") = 'integer' AND "applied_at" = 0
                    THEN ?1
                WHEN typeof("applied_at") = 'integer'
                    THEN strftime('%Y-%m-%dT%H:%M:%S',
                        CASE WHEN "applied_at" < 0 AND "applied_at" % 1000 != 0
                             THEN "applied_at" / 1000 - 1
                             ELSE "applied_at" / 1000
                        END,
                        'unixepoch'
                    ) || printf('.%03dZ',
                        CASE WHEN "applied_at" < 0 AND "applied_at" % 1000 != 0
                             THEN 1000 + "applied_at" % 1000
                             ELSE "applied_at" % 1000
                        END
                    )
                WHEN typeof("applied_at") = 'text'
                    AND "applied_at" = '1970-01-01T00:00:00.000Z'
                    THEN ?1
                ELSE "applied_at"
            END
            WHERE typeof("applied_at") = 'integer'
               OR (typeof("applied_at") = 'text'
                   AND "applied_at" = '1970-01-01T00:00:00.000Z')
            """)
        defer { stmt.finalize() }
        try stmt.bind(.text(ISO8601.string(from: now)), at: 1)
        _ = try stmt.step()
    }
}
