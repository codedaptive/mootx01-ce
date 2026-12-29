// UpgradePostgreSQLEstateTests+AuditFixtures.swift
//
// UpgradePostgreSQLEstateTests' audit fixtures on the live PostgreSQL database: the legacy
// `hlc_packed` layout, its row, and the open that reads the converted rows.

#if os(macOS)
import ArgumentParser
import Foundation
@_spi(Testing) import GeniusLocusKit
import PersistenceKit
import PersistenceKitPostgreSQL
import PersistenceKitPostgreSQLTestSupport
import SubstrateTypes
import Testing
@testable import MootInstallerCore
@testable import mootx01

extension DrainClosesEstateTests.UpgradePostgreSQLEstateTests {
    // MARK: - Fixtures

    /// The legacy audit table (`hlc_packed`) in the estate schema, with the two
    /// secondary indexes the older layout created. The ladder converts it in place.
    static func createPackedLayoutTable(_ url: String) async throws {
        for statement in [
            "CREATE SCHEMA IF NOT EXISTS \"moot\"",
            """
            CREATE TABLE "moot"."_storagekit_audit" (
              "event_id" UUID NOT NULL, "hlc_packed" BIGINT NOT NULL, "estate_uuid" UUID NOT NULL,
              "row_id" UUID NOT NULL, "verb" TEXT NOT NULL, "before_adj" BIGINT, "before_op" BIGINT,
              "before_prov" BIGINT, "after_adj" BIGINT NOT NULL, "after_op" BIGINT NOT NULL,
              "after_prov" BIGINT NOT NULL, "before_udc" BIGINT, "before_qid" BIGINT,
              "after_udc" BIGINT NOT NULL, "after_qid" BIGINT NOT NULL, "actor" TEXT NOT NULL,
              "reason" TEXT,
              PRIMARY KEY ("event_id", "hlc_packed"))
            """,
            "CREATE INDEX \"idx_audit_row_id\" ON \"moot\".\"_storagekit_audit\" (\"row_id\")",
            "CREATE INDEX \"idx_audit_hlc\" ON \"moot\".\"_storagekit_audit\" (\"hlc_packed\")",
        ] {
            // `strings` runs one statement and returns its first column; DDL returns no rows.
            _ = try await PostgreSQLTestDatabase.strings(statement, in: url)
        }
    }

    /// One legacy-layout row holding `event`. `hlc_packed` is `HLC.packed` read as
    /// a signed 64-bit value, the way the older layout stored it.
    static func insertPackedLayoutRow(_ url: String, _ event: AuditEvent) async throws {
        func int(_ value: Int64?) -> String { value.map(String.init) ?? "NULL" }
        let pairs: [(column: String, value: String)] = [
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
            ("reason", event.reason.map(SQLQuoting.stringLiteral) ?? "NULL"),
        ]
        let sql = "INSERT INTO \"moot\".\"_storagekit_audit\" (\(pairs.map(\.column).joined(separator: ", "))) "
            + "VALUES (\(pairs.map(\.value).joined(separator: ", ")))"
        _ = try await PostgreSQLTestDatabase.strings(sql, in: url)
    }

    /// An event with every field set, for the legacy row. Its physical time sits
    /// inside the 40 bits `HLC.packed` keeps, so the conversion recovers it exactly,
    /// and its negative node id exercises the signed-byte derivation.
    static func legacyEvent() -> AuditEvent {
        AuditEvent(
            estateUuid: UUID(), rowId: UUID(),
            hlc: HLC(physicalTime: 1_000_000_000_123, logicalCount: 7, nodeID: -3),
            verb: "store",
            beforeBitmaps: (1, 2, 3), afterBitmaps: (4, 5, 6),
            beforeLatticeAnchor: LatticeAnchor(udcCode: 70, qidPointer: 71),
            afterLatticeAnchor: LatticeAnchor(udcCode: 80, qidPointer: 81),
            actor: "packed-layout-row", reason: "legacy")
    }

    /// Open a PostgreSQL storage on `url`, run `body`, and close the storage on every
    /// path. A pool dropped without `close()` aborts the test process, so the close
    /// is not optional.
    static func withOpenStorage<T>(_ url: String, _ body: (PostgreSQLStorage) async throws -> T) async throws -> T {
        let storage = PostgreSQLStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .postgresql(connectionString: url, poolSize: 2)))
        do {
            try await storage.open(schema: openSchema)
            let result = try await body(storage)
            await storage.close()
            return result
        } catch {
            await storage.close()
            throw error
        }
    }

    /// Every field of each event, for comparison. `AuditEvent` carries tuples and is
    /// not `Equatable`, so the comparison is made on these strings.
    static func fields(_ events: [AuditEvent]) -> [String] {
        events.map { e in
            "\(e.eventID) \(e.estateUuid) \(e.rowId) \(e.hlc.physicalTime)/\(e.hlc.logicalCount)/\(e.hlc.nodeID) "
                + "\(e.verb) \(String(describing: e.beforeBitmaps)) \(e.afterBitmaps) "
                + "\(String(describing: e.beforeLatticeAnchor.map { ($0.udcCode, $0.qidPointer) })) "
                + "\(e.afterLatticeAnchor.udcCode)/\(e.afterLatticeAnchor.qidPointer) \(e.actor) \(String(describing: e.reason))"
        }
    }
}
#endif
