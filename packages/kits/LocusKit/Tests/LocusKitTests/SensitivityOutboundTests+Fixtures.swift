// SensitivityOutboundTests+Fixtures.swift
//
// The shared helpers of SensitivityOutboundTests: the free functions and lets every part of the
// suite calls unqualified (internal so each part's file reaches them), and the in-memory Fixture.

import Foundation
import os
import Testing
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitSQLite
import SubstrateTypes
@testable import LocusKit

let restricted: Int64 = 32 << 6
let elevated: Int64 = 16 << 6

/// A row's values: its id as lower-case UUID text and, when given, its bitmap.
func row(_ key: UUID, _ bits: Int64?) -> [String: TypedValue] {
    var values: [String: TypedValue] = ["id": .text(key.uuidString.lowercased())]
    if let bits { values["adjectiveBitmap"] = .bitmap(bits) }
    return values
}

/// A change as a backend emits it, with an HLC and changed columns so a
/// forwarded change can be told from a synthetic tombstone.
func change(_ table: String, _ event: StorageEvent, _ key: UUID,
            _ values: [String: TypedValue]?) -> TableChange {
    TableChange(table: table, event: event, rowKey: key, values: values,
                hlc: HLC(physicalTime: 1_700_000_000_000, logicalCount: 2, nodeID: 3),
                origin: .local, changedColumns: ["adjectiveBitmap"])
}

let everyEvent: Set<StorageEvent> = [.insert, .update, .delete]

/// The six tables, with `id` as TEXT unless `uuidID` declares it UUID.
func sixTables(_ names: [String], uuidID: Bool = false) -> SchemaDeclaration {
    SchemaDeclaration(kitID: "SensitivityOutboundProbe", version: 1, tables: names.map { name in
        var columns: [ColumnDeclaration] = [uuidID ? .uuid("id") : .text("id"),
                                            .bitmap("adjectiveBitmap", nullable: true),
                                            .bitmap("operationalBitmap", nullable: true)]
        if name == "kg_facts" { columns.append(.text("sourceDrawerID", nullable: true)) }
        return TableDeclaration(name: name, columns: columns, primaryKey: ["id"])
    })
}

func store(_ storage: any Storage, _ table: String, _ key: UUID, _ bits: Int64?) async throws {
    _ = try await storage.rowStore.insert(table: table, values: row(key, bits))
}

func observe(_ ceiling: SensitivityFilteredStorage, _ table: String,
             _ events: Set<StorageEvent> = everyEvent) -> SensitivityOutboundTests.Output {
    SensitivityOutboundTests.Output(ceiling.observer.observe(table: table, events: events))
}

/// The synthetic tombstone's shape (C1.1).
func expectTombstone(_ change: TableChange?, _ table: String, _ key: UUID, _ label: String) {
    guard let change else { return }
    #expect(change.table == table, "\(label): the tombstone names the table")
    #expect(change.event == .delete, "\(label): the tombstone is a delete")
    #expect(change.rowKey == key, "\(label): the tombstone names the row key")
    #expect(change.values == nil, "\(label): the tombstone carries no values")
    #expect(change.hlc == nil, "\(label): the tombstone carries no HLC")
    #expect(change.origin == .local, "\(label): the tombstone is local")
    #expect(change.changedColumns == nil, "\(label): the tombstone names no columns")
}

/// The change arrived unchanged.
func expectUnchanged(_ got: TableChange?, _ sent: TableChange, _ label: String) {
    guard let got else { return }
    #expect(got.table == sent.table, "\(label): table unchanged")
    #expect(got.event == sent.event, "\(label): event unchanged")
    #expect(got.rowKey == sent.rowKey, "\(label): row key unchanged")
    #expect(got.values == sent.values, "\(label): values unchanged")
    #expect(got.hlc == sent.hlc, "\(label): HLC unchanged")
    #expect(got.origin == sent.origin, "\(label): origin unchanged")
    #expect(got.changedColumns == sent.changedColumns, "\(label): changed columns unchanged")
}

/// A SQLite estate over a scratch file.
func sqliteProbe(_ schema: SchemaDeclaration) async throws -> any Storage {
    let base = TestStorage.sqlite(TestStorage.tempURL())
    try await base.open(schema: schema)
    return base
}

extension SensitivityOutboundTests {
    /// An in-memory estate with the vector's six tables, under a scripted
    /// observer. `storage` is what the wrapper is built over; `inner` is where the
    /// test stores rows.
    struct Fixture {
        let inner: any Storage
        let observer: ScriptedObserver
        let storage: ScriptedStorage

        init(rows: (any RowStore)? = nil, fault: ReadFault? = nil) async throws {
            let memory = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
            try await memory.open(schema: sixTables(try OutboundVector.load().tables))
            let scripted = ScriptedObserver()
            inner = memory
            observer = scripted
            storage = ScriptedStorage(inner: memory, rows: rows, scripted: scripted, fault: fault)
        }
    }
}
