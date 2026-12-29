// KitIDValidationSnapshotFixtures.swift
//
// The storage, ledger reads and state snapshots of PostgreSQLKitIDValidationTests
// (KitIDValidationTests.swift).

import Foundation
import PersistenceKit
import PersistenceKitPostgreSQL
import PersistenceKitPostgreSQLTestSupport
import Testing

extension PostgreSQLKitIDValidationTests {
    /// Run `body` on a storage for `url` and close the storage on every path: a connection dropped unclosed
    /// traps in PostgresNIO, which would hide the error the body threw.
    func withStorage(_ url: String, _ body: (PostgreSQLStorage) async throws -> Void) async throws {
        let storage = PostgreSQLStorage(configuration: EstateConfiguration(
            estateID: UUID(),
            backend: .postgresql(connectionString: url, poolSize: 2)))
        do {
            try await body(storage)
        } catch {
            await storage.close()
            throw error
        }
        await storage.close()
    }

    /// The names of `drawers`' physical columns, through this snapshot's catalog reader.
    func drawersColumns(_ read: (String) async throws -> [String]) async throws -> String {
        try await read(
            "SELECT column_name::text FROM information_schema.columns WHERE table_name = 'drawers' ORDER BY column_name"
        ).joined(separator: ",")
    }

    /// The whole estate ledger, `moot._storagekit_meta`, as sorted "key=value" lines joined by ";". The catalog
    /// is checked first, so an absent ledger reads as "absent" rather than as an error. No kit ID is bound into
    /// these reads, so an ID with a NUL byte cannot make the snapshot itself fail.
    func wholeLedger(_ read: (String) async throws -> [String]) async throws -> String {
        let present = try await read("""
            SELECT c.relname::text
            FROM pg_class c JOIN pg_namespace n ON n.oid = c.relnamespace
            WHERE n.nspname = 'moot' AND c.relname = '_storagekit_meta' AND c.relkind IN ('r', 'p')
            """)
        guard !present.isEmpty else { return "absent" }
        return try await read("""
            SELECT "key"::text || '=' || "value"::text FROM "moot"."_storagekit_meta" ORDER BY "key"
            """).joined(separator: ";")
    }

    /// Populate OldKit's version-1 drawers with a base row, retaining any sentinel already there.
    /// `Bystander` (7) and `NewKit` (2) hold ledger rows and no tables.
    func populate(_ storage: any Storage) async throws {
        try await storage.open(schema: Self.baseLayout("OldKit"))
        _ = try await storage.rowStore.insert(table: "drawers", values: [
            "id": .uuid(UUID()), "name": .text("base drawer"),
        ])
        try await storage.open(schema: SchemaDeclaration(kitID: "Bystander", version: 7, tables: []))
        try await storage.open(schema: SchemaDeclaration(kitID: "NewKit", version: 2, tables: []))
    }

    /// Row facts retain every typed column value; other facts carry their read result.
    enum Fact: Equatable, Sendable {
        case text(String)
        case rows([[String: TypedValue]])
    }

    /// The text of `body`, or the error it throws. A failed read is a fact too.
    static func read(_ body: () async throws -> String) async -> Fact {
        do {
            return .text(try await body())
        } catch {
            return .text("threw \(error)")
        }
    }

    /// The facts a refused call must leave as they were: the ledger readings of `kits` (valid IDs only), whether
    /// the database holds no tables, and each table's existence and complete typed rows, plus the physical columns.
    func facts(
        _ storage: any Storage, kits: [String], tables: [String], physical: () async throws -> String
    ) async -> [String: Fact] {
        var out: [String: Fact] = [:]
        out["hasNoTables"] = await Self.read { String(describing: try await storage.hasNoTables()) }
        for kit in kits {
            out["ledger \(kit.debugDescription)"] = await Self.read {
                String(describing: try await storage.schemaLedgerVersion(for: kit))
            }
        }
        for table in tables {
            out["exists \(table)"] = await Self.read { String(describing: try await storage.tableExists(table)) }
            do {
                // Every fixture table has a unique id; sort rows by it, then compare
                // complete typed maps, whose equality is independent of column order.
                out["rows \(table)"] = .rows(try await storage.rowStore.query(table: table, where: nil)
                    .map(\.values).sorted { String(reflecting: $0["id"]) < String(reflecting: $1["id"]) })
            } catch {
                out["rows \(table)"] = .text("threw \(error)")
            }
        }
        out["physical"] = await Self.read(physical)
        return out
    }

    /// The facts for the valid `kits` and `tables`, plus the whole ledger covering invalid IDs.
    /// All snapshots in a test share its admin reader, avoiding a connection handshake per snapshot.
    func snapshot(
        _ storage: any Storage, _ read: (String) async throws -> [String], kits: [String], tables: [String]
    ) async -> [String: Fact] {
        var out = await facts(storage, kits: kits, tables: tables, physical: { try await drawersColumns(read) })
        out["whole ledger"] = await Self.read { try await wholeLedger(read) }
        return out
    }

    /// The keys whose values differ between `before` and `after`, with both values.
    static func changes(_ before: [String: Fact], _ after: [String: Fact]) -> [String] {
        Set(before.keys).union(after.keys).sorted().compactMap { key -> String? in
            guard before[key] != after[key] else { return nil }
            return "\(key): \(String(describing: before[key])) -> \(String(describing: after[key]))"
        }
    }
}
