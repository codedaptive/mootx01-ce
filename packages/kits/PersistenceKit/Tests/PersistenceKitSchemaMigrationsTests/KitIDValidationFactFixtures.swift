import Foundation
import PersistenceKit
import PersistenceKitSQLite
import PersistenceKitTestSupport
import SQLCipher
import Testing

extension SQLiteKitIDValidationTests {

    enum Fact: Equatable {
        case text(String)
        case rows([[String: TypedValue]])
    }

    private static func read(_ body: () async throws -> String) async -> Fact {
        do {
            return .text(try await body())
        } catch {
            return .text("threw \(error)")
        }
    }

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
                out["rows \(table)"] = .rows(try await storage.rowStore.query(table: table, where: nil)
                    .map(\.values).sorted { String(reflecting: $0["id"]) < String(reflecting: $1["id"]) })
            } catch {
                out["rows \(table)"] = .text("threw \(error)")
            }
        }
        out["physical"] = await Self.read(physical)
        return out
    }

    func snapshot(
        _ storage: any Storage, _ url: URL, kits: [String], tables: [String]
    ) async -> [String: Fact] {
        await facts(storage, kits: kits, tables: tables, physical: { try self.physicalColumns(url) })
    }

    static func changes(_ before: [String: Fact], _ after: [String: Fact]) -> [String] {
        Set(before.keys).union(after.keys).sorted().compactMap { key -> String? in
            guard before[key] != after[key] else { return nil }
            return "\(key): \(String(describing: before[key])) -> \(String(describing: after[key]))"
        }
    }

    static func expectConstraintViolation(
        _ label: String, sourceLocation: SourceLocation = #_sourceLocation, _ body: () async throws -> Void
    ) async {
        do {
            try await body()
            Issue.record("\(label): the call accepted an invalid kit ID", sourceLocation: sourceLocation)
        } catch StorageError.constraintViolation(detail: _) {
        } catch {
            Issue.record("\(label): expected constraintViolation, got \(error)", sourceLocation: sourceLocation)
        }
    }

    static func expectAccepted(
        _ label: String, sourceLocation: SourceLocation = #_sourceLocation, _ body: () async throws -> Void
    ) async {
        do {
            try await body()
        } catch {
            Issue.record("\(label): expected acceptance, got \(error)", sourceLocation: sourceLocation)
        }
    }

    static func expectInvalidIdentifier(
        _ label: String, named expected: String, sourceLocation: SourceLocation = #_sourceLocation,
        _ body: () async throws -> Void
    ) async {
        do {
            try await body()
            Issue.record("\(label): the call accepted an invalid identifier", sourceLocation: sourceLocation)
        } catch StorageError.invalidIdentifier(let name) {
            #expect(Array(name.utf8) == Array(expected.utf8),
                    "\(label): reported \(Array(name.utf8)), expected \(Array(expected.utf8))",
                    sourceLocation: sourceLocation)
        } catch {
            Issue.record("\(label): expected invalidIdentifier(name: \(expected)), got \(error)",
                         sourceLocation: sourceLocation)
        }
    }

    func expectRenamesRefused(_ storage: any Storage, _ url: URL, pairs: [(String, String)]) async {
        let kits = Set(Self.renameKits + pairs.flatMap { [$0.0, $0.1] }).sorted()
        var before = await snapshot(storage, url, kits: kits, tables: ["drawers"])
        for (from, to) in pairs {
            let label = "rename \(from.debugDescription) to \(to.debugDescription)"
            await Self.expectConstraintViolation(label) {
                _ = try await storage.renameSchemaKit(from: from, to: to)
            }
            let after = await snapshot(storage, url, kits: kits, tables: ["drawers"])
            let diff = Self.changes(before, after)
            #expect(diff.isEmpty, "\(label) changed state: \(diff)")
            before = after
        }
    }

    func expectSentinelFirst(
        _ storage: any Storage, _ stream: AsyncStream<TableChange>,
        table: String = "kit_id_refused_probe", extraValues: [String: TypedValue] = [:]
    ) async throws {
        let sentinel = UUID()
        var values = extraValues
        values["id"] = .uuid(sentinel)
        _ = try await storage.rowStore.insert(table: table, values: values)
        var iterator = stream.makeAsyncIterator()
        let delivered = await iterator.next()
        #expect(delivered?.rowKey == sentinel,
                "the first change after the refusals must be the sentinel, got \(String(describing: delivered))")
    }
}
