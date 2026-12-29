@testable import PersistenceKitSchemaMigrations
import PersistenceKitPostgreSQL
import PersistenceKitPostgreSQLTestSupport
import Foundation
import PersistenceKit
import Testing

extension PostgreSQLArchiveSchemasTests {
    func scalar(_ sql: String, _ read: Read) async throws -> String {
        let result = try await read(sql)
        #expect(result.count == 1, "\(sql) returns one row: \(result)")
        return try #require(result.first)
    }

    func schemaExists(_ read: Read, _ schema: String) async throws -> Bool {
        try await scalar(
            "SELECT (EXISTS (SELECT 1 FROM pg_namespace WHERE nspname = \(lit(schema))))::text", read) == "true"
    }

    func relationExists(_ read: Read, _ schema: String, _ name: String) async throws -> Bool {
        try await scalar("""
            SELECT (EXISTS (SELECT 1 FROM pg_class r JOIN pg_namespace n ON n.oid = r.relnamespace
            WHERE n.nspname = \(lit(schema)) AND r.relname = \(lit(name))))::text
            """, read) == "true"
    }

    static func compareBytes(_ x: String, _ y: String) -> Int {
        let (p, q) = (Array(x.utf8), Array(y.utf8))
        if p == q { return 0 }
        return p.lexicographicallyPrecedes(q) ? -1 : 1
    }

    static func bytesPrecede(_ x: String, _ y: String) -> Bool {
        compareBytes(x, y) < 0
    }

    static func sourceOrder(_ x: ArchivedRelation, _ y: ArchivedRelation) -> Bool {
        let schemas = compareBytes(x.sourceSchema, y.sourceSchema)
        if schemas != 0 { return schemas < 0 }
        return compareBytes(x.sourceName, y.sourceName) < 0
    }

    func relationsIn(_ read: Read, _ schema: String) async throws -> [(name: String, kind: String)] {
        let lines = try await read("""
            SELECT r.relkind::text || '|' || r.relname::text FROM pg_class r
            JOIN pg_namespace n ON n.oid = r.relnamespace
            WHERE n.nspname = \(lit(schema)) AND r.relkind::text IN ('r','p','v','m','S','f','i','I')
            """)
        let relations = lines.map { line -> (name: String, kind: String) in
            let parts = line.split(separator: "|", maxSplits: 1, omittingEmptySubsequences: false)
            return (name: String(parts[1]), kind: String(parts[0]))
        }
        return relations.sorted { x, y in
            let names = Self.compareBytes(x.name, y.name)
            return names != 0 ? names < 0 : Self.bytesPrecede(x.kind, y.kind)
        }
    }

    func archivedName(_ read: Read, _ schema: String, _ name: String) async throws -> String {
        try await scalar("SELECT 'a_' || md5(\(lit("\(schema).\(name)")))", read)
    }

    func manifestRows(_ read: Read) async throws -> [String] {
        try await read("""
            SELECT "source_schema" || '|' || "source_name" || '|' || "archived_name" || '|' || "relkind"
            FROM \(inArchive(Self.manifestTable)) ORDER BY "archived_name" COLLATE "C"
            """)
    }

    func createItems(_ read: Read, schema: String, labels: [String]) async throws {
        let s = ident(schema)
        _ = try await read("CREATE SCHEMA \(s)")
        _ = try await read("CREATE TABLE \(s).\"items\" (\"label\" TEXT PRIMARY KEY, \"n\" BIGINT NOT NULL)")
        for (i, label) in labels.enumerated() {
            _ = try await read("INSERT INTO \(s).\"items\" (\"label\", \"n\") VALUES (\(lit(label)), \(i + 1))")
        }
    }
}
