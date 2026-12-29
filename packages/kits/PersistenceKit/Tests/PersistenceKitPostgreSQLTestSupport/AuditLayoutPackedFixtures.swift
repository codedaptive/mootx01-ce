import PersistenceKitPostgreSQL
import Foundation
import PersistenceKit
import SubstrateTypes

package extension AuditLayoutFixtures {
    static var sharedAuditColumns: [String] { [
        "actor:text", "after_adjective:bigint", "after_lattice_anchor:bigint", "after_lattice_qid:bigint",
        "after_operational:bigint", "after_provenance:bigint", "before_adjective:bigint",
        "before_lattice_anchor:bigint", "before_lattice_qid:bigint", "before_operational:bigint",
        "before_provenance:bigint", "estate_uuid:text", "event_id:text", "hlc:bigint", "logical_count:bigint",
        "node_id:bigint", "physical_time:bigint", "reason:text", "row_id:text", "verb:text",
    ]
    }

    static var sharedAuditIndexes: [String] { [
        "_storagekit_audit_chrono", "_storagekit_audit_pkey", "_storagekit_audit_row_chrono",
    ]
    }

    static var auditColumnDefinitionsSQL: String { """
        SELECT column_name::text || ' ' || data_type::text || ' ' || is_nullable::text || ' '
          || coalesce(column_default::text, '-')
        FROM information_schema.columns
        WHERE table_schema = 'moot' AND table_name = '_storagekit_audit' ORDER BY column_name
        """
    }

    static var auditIndexDefinitionsSQL: String {
        "SELECT indexdef::text FROM pg_indexes WHERE schemaname = 'moot' AND tablename = '_storagekit_audit' ORDER BY indexname"
    }

    func auditColumnDefinitions(_ url: String) async throws -> [String] {
        try await PostgreSQLTestDatabase.strings(Self.auditColumnDefinitionsSQL, in: url)
    }

    func auditDefinitions(_ url: String) async throws -> (columns: [String], indexes: [String]) {
        try await PostgreSQLTestDatabase.withStatements(in: url) { read in
            (try await read(Self.auditColumnDefinitionsSQL), try await read(Self.auditIndexDefinitionsSQL))
        }
    }

    func freshAuditDefinitions(base: String) async throws -> (columns: [String], indexes: [String]) {
        let databases = PostgreSQLTestDatabaseSet(base: base)
        let definitions: (columns: [String], indexes: [String])
        do {
            let storage = try await databases.makeStorage(poolSize: 2)
            guard case let .postgresql(url, _, _, _) = storage.configuration.backend else {
                fatalError("unreachable: PostgreSQLStorage requires a .postgresql backend")
            }
            try await storage.open(schema: Self.schema)
            definitions = try await auditDefinitions(url)
        } catch {
            await databases.dropAll()
            throw error
        }
        await databases.dropAll()
        return definitions
    }

    func createPackedLayoutTable(_ url: String, withReason: Bool) async throws {
        let reasonColumn = withReason ? ", \"reason\" TEXT" : ""
        try await PostgreSQLTestDatabase.withStatements(in: url) { read in
            for statement in [
                "CREATE SCHEMA IF NOT EXISTS \"moot\"",
                """
                CREATE TABLE "moot"."_storagekit_audit" (
                  "event_id" UUID NOT NULL, "hlc_packed" BIGINT NOT NULL, "estate_uuid" UUID NOT NULL,
                  "row_id" UUID NOT NULL, "verb" TEXT NOT NULL, "before_adj" BIGINT, "before_op" BIGINT,
                  "before_prov" BIGINT, "after_adj" BIGINT NOT NULL, "after_op" BIGINT NOT NULL,
                  "after_prov" BIGINT NOT NULL, "before_udc" BIGINT, "before_qid" BIGINT,
                  "after_udc" BIGINT NOT NULL, "after_qid" BIGINT NOT NULL, "actor" TEXT NOT NULL\(reasonColumn),
                  PRIMARY KEY ("event_id", "hlc_packed"))
                """,
                "CREATE INDEX \"idx_audit_row_id\" ON \"moot\".\"_storagekit_audit\" (\"row_id\")",
                "CREATE INDEX \"idx_audit_hlc\" ON \"moot\".\"_storagekit_audit\" (\"hlc_packed\")",
            ] {
                _ = try await read(statement)
            }
        }
    }

    func insertPackedLayoutRow(_ url: String, _ event: AuditEvent, withReason: Bool) async throws {
        func int(_ value: Int64?) -> String { value.map(String.init) ?? "NULL" }
        var pairs: [(column: String, value: String)] = [
            ("event_id", SQLQuoting.stringLiteral(event.eventID.uuidString)),
            ("hlc_packed", int(Int64(bitPattern: event.hlc.packed))),
            ("estate_uuid", SQLQuoting.stringLiteral(event.estateUuid.uuidString)),
            ("row_id", SQLQuoting.stringLiteral(event.rowId.uuidString)),
            ("verb", SQLQuoting.stringLiteral(event.verb)),
            ("before_adj", int(event.beforeBitmaps?.adjective)),
            ("before_op", int(event.beforeBitmaps?.operational)),
            ("before_prov", int(event.beforeBitmaps?.provenance)),
            ("after_adj", int(event.afterBitmaps.adjective)),
            ("after_op", int(event.afterBitmaps.operational)),
            ("after_prov", int(event.afterBitmaps.provenance)),
            ("before_udc", int(event.beforeLatticeAnchor.map { Int64(bitPattern: $0.udcCode) })),
            ("before_qid", int(event.beforeLatticeAnchor.map { Int64(bitPattern: $0.qidPointer) })),
            ("after_udc", int(Int64(bitPattern: event.afterLatticeAnchor.udcCode))),
            ("after_qid", int(Int64(bitPattern: event.afterLatticeAnchor.qidPointer))),
            ("actor", SQLQuoting.stringLiteral(event.actor)),
        ]
        if withReason {
            pairs.append(("reason", event.reason.map(SQLQuoting.stringLiteral) ?? "NULL"))
        }
        let sql = "INSERT INTO \"moot\".\"_storagekit_audit\" (\(pairs.map(\.column).joined(separator: ", "))) "
            + "VALUES (\(pairs.map(\.value).joined(separator: ", ")))"
        _ = try await PostgreSQLTestDatabase.strings(sql, in: url)
    }

    static func legacyEvent(actor: String = "packed-layout-row", reason: String? = "legacy") -> AuditEvent {
        AuditEvent(
            estateUuid: UUID(), rowId: UUID(),
            hlc: HLC(physicalTime: 1_000_000_000_123, logicalCount: 7, nodeID: -3),
            verb: "store",
            beforeBitmaps: (1, 2, 3), afterBitmaps: (4, 5, 6),
            beforeLatticeAnchor: LatticeAnchor(udcCode: 70, qidPointer: 71),
            afterLatticeAnchor: LatticeAnchor(udcCode: 80, qidPointer: 81),
            actor: actor, reason: reason)
    }
}
