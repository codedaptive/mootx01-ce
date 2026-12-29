// KitIDFactFixtures.swift
//
// The facts InMemoryKitIDValidationTests reads before and after a refused call, and
// the diff of two readings. The suite is in KitIDValidationTests.swift.

import Foundation
import PersistenceKit
import PersistenceKitInMemory
import Testing

extension InMemoryKitIDValidationTests {

    /// Row facts retain every typed column value; other facts carry their read result.
    enum Fact: Equatable {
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

    /// The facts a refused call must leave as they were: each kit's ledger reading, whether the
    /// database holds no tables, and each table's existence and complete typed rows, plus the physical fact.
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

    /// The snapshot of `tables` and `kits`.
    func snapshot(_ storage: any Storage, kits: [String], tables: [String]) async -> [String: Fact] {
        await facts(storage, kits: kits, tables: tables, physical: { "n/a" })
    }

    /// The keys whose values differ between `before` and `after`, with both values.
    static func changes(_ before: [String: Fact], _ after: [String: Fact]) -> [String] {
        Set(before.keys).union(after.keys).sorted().compactMap { key -> String? in
            guard before[key] != after[key] else { return nil }
            return "\(key): \(String(describing: before[key])) -> \(String(describing: after[key]))"
        }
    }
}
