import Foundation
import PersistenceKit
import PersistenceKitInMemory
import SubstrateTypes
import Testing
@testable import LocusKit

// R-7's ledger reads at the inbound sync seam decide whether `erasure_ledger`
// exists by asking the base (`Storage.tableExists`) before the write's or
// delete's transaction opens, never by matching a query error's text (settled
// rule S-205). These gates hold whatever error a backend raises for a table it
// does not hold: the doubles in InboundLedgerPresenceTestsSupport.swift throw errors no text matcher recognises,
// and errors that look like an absent table on a storage that has one. The
// Rust twins are in rust/tests/inbound_erased_drawer_guard_tests/ledger_probe_presence.rs and ledger_probe_order.rs.

@Suite("Inbound sync reads erasure_ledger by its probed presence, never by error text (S-205)")
struct InboundLedgerPresenceTests {

    static let ledger = "erasure_ledger"

    static let refusal = "R-7: a write to an erased drawer is refused"

    func schema(ledger: Bool) -> SchemaDeclaration {
        let drawers = TableDeclaration(name: "drawers", columns: [
            ColumnDeclaration(name: "id", type: .text, nullable: false),
            ColumnDeclaration(name: "content", type: .text, nullable: false),
            ColumnDeclaration(name: "tombstonedAt", type: .timestamp, nullable: true)],
            primaryKey: ["id"])
        let notes = TableDeclaration(name: "notes", columns: [
            ColumnDeclaration(name: "id", type: .text, nullable: false),
            ColumnDeclaration(name: "body", type: .text, nullable: false)],
            primaryKey: ["id"])
        return SchemaDeclaration(kitID: "r7-ledger-presence-test", version: 1,
                                 tables: [drawers, notes] + (ledger ? [ErasureLedgerSchema.ledgerTable] : []))
    }

    func drawer(_ id: String, _ content: String, tombstoned: Bool = false) -> [String: TypedValue] {
        ["id": .text(id), "content": .text(content),
         "tombstonedAt": tombstoned ? .timestamp(Date(timeIntervalSince1970: 1_700_000_000)) : .null]
    }

    func key(_ id: String) -> StoragePredicate { .eq(Column(table: "drawers", name: "id"), .text(id)) }

    /// The entry points an engine reaches the seam by.
    enum Entry: CaseIterable, Sendable { case seamDirect, seamTransaction, ceilingDirect, ceilingTransaction }

    func wrapper(_ base: ProbeStorage, _ entry: Entry) -> any Storage {
        switch entry {
        case .seamDirect, .seamTransaction: return InboundSyncStorage(wrapping: base, now: TestInstant.clock)
        case .ceilingDirect, .ceilingTransaction: return SensitivityFilteredStorage(wrapping: base, now: TestInstant.clock)
        }
    }

    func inTransaction(_ entry: Entry) -> Bool { entry == .seamTransaction || entry == .ceilingTransaction }

    func upsertSync(_ base: ProbeStorage, _ entry: Entry, _ values: [String: TypedValue],
                    table: String = "drawers") async throws {
        let storage = wrapper(base, entry)
        if inTransaction(entry) {
            try await storage.transaction(isolation: .serializable) { txn in
                _ = try await txn.rowStore.upsertSync(table: table, values: values, conflictColumns: ["id"])
            }
        } else {
            _ = try await storage.rowStore.upsertSync(table: table, values: values, conflictColumns: ["id"])
        }
    }

    func deleteSync(_ base: ProbeStorage, _ entry: Entry, table: String = "drawers",
                    _ predicate: StoragePredicate) async throws -> Int {
        let storage = wrapper(base, entry)
        if inTransaction(entry) {
            return try await storage.transaction(isolation: .serializable) { txn in
                try await txn.rowStore.deleteSync(table: table, where: predicate)
            }
        }
        return try await storage.rowStore.deleteSync(table: table, where: predicate)
    }

    func count(_ base: ProbeStorage, _ table: String = "drawers") async throws -> Int {
        try await base.base.rowStore.count(table: table, where: nil)
    }

    /// Expect `body` to throw exactly `expected`.
    func expectThrows(_ expected: StorageError, _ label: String,
                      _ body: () async throws -> Void) async {
        do {
            try await body()
            Issue.record("\(label): expected \(expected), nothing was thrown")
        } catch let error as StorageError {
            #expect(error == expected, "\(label)")
        } catch {
            Issue.record("\(label): unexpected \(error)")
        }
    }
}
