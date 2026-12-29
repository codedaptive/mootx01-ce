// InboundDeviceLocalBitsTests+MinimalTable.swift
// InboundDeviceLocalBitsTests: the guard's own behaviour on the minimal table: refusal, changed content, same content.

import Foundation
import PersistenceKit
import PersistenceKitInMemory
import Testing
@testable import LocusKit

extension InboundDeviceLocalBitsTests {
    // MARK: Minimal table (the guard's own behaviour)

    @Test("an operationalBitmap the guard cannot read is refused on both tables and both paths, naming no value")
    func anUnreadableBitmapTypeIsRefused() async throws {
        let secret = "7340032-peer-value"
        for value in [TypedValue.text(secret), .float(Double(Self.mask)), .null] {
            let (base, seam) = try await minimal()
            for table in ["drawers", "kg_facts"] {
                var values = row("hello", value)
                if table == "kg_facts" { values["content"] = nil }
                for path in ["upsertSync", "insertSync"] {
                    do {
                        if path == "upsertSync" {
                            _ = try await seam.rowStore.upsertSync(table: table, values: values, conflictColumns: ["id"])
                        } else {
                            _ = try await seam.rowStore.insertSync(table: table, values: values)
                        }
                        Issue.record("\(table) \(path) \(value): accepted")
                    } catch let error as StorageError {
                        #expect(!"\(error)".contains(secret), "the refusal names the type, never the value")
                    }
                }
                #expect(try await stored(base, table) == nil, "\(table): nothing was stored")
            }
            // An owed row whose content changes, sent with an unreadable type.
            _ = try await base.rowStore.insert(table: "drawers", values: row("old", .bitmap(0)))
            await #expect(throws: StorageError.self) {
                _ = try await seam.rowStore.upsertSync(table: "drawers", values: row("new", value), conflictColumns: ["id"])
            }
            #expect(try await stored(base).map { $0 & Self.mask } == 0, "the owed row stays owed")
        }
        let (base, seam) = try await minimal()
        _ = try await seam.rowStore.upsertSync(table: "drawers", values: row("hello", .bitmap(Self.mask)), conflictColumns: ["id"])
        #expect(try await stored(base).map { $0 & Self.mask } == 0, "a readable new row arrives owed")
    }

    @Test("changed content without bits clears the stored bits 27, 28 and 29; other bits stay")
    func changedContentWithoutBitsClearsTheStoredBits() async throws {
        let (base, seam) = try await minimal()
        let other: Int64 = 1 << 26
        let held = DrawerFeatureFlags.spanIndexed.rawValue | DrawerFeatureFlags.factsExtracted.rawValue
        _ = try await base.rowStore.insert(table: "drawers", values: row("old", .bitmap(held | other)))
        _ = try await seam.rowStore.upsertSync(table: "drawers", values: row("old", nil), conflictColumns: ["id"])
        #expect(try await stored(base).map { $0 & Self.mask } == held, "same content: the stored bits stay")
        _ = try await seam.rowStore.upsertSync(table: "drawers", values: row("NEW CONTENT", nil), conflictColumns: ["id"])
        #expect(try await stored(base) == other, "changed content owes the work again; other bits stay")
    }

    @Test("a sent bitmap keeps this device's bits for the same content and kind, and its own type")
    func sameContentKeepsTheLocalBits() async throws {
        let (base, seam) = try await minimal()
        let spanned = DrawerFeatureFlags.spanIndexed.rawValue
        _ = try await base.rowStore.insert(table: "drawers", values: row("same", .bitmap(spanned)))
        // The peer sends bits 28 and 29 and not 27, as an int.
        let peer = DrawerFeatureFlags.factsExtracted.rawValue | DrawerFeatureFlags.factsRejected.rawValue | (1 << 26)
        _ = try await seam.rowStore.upsertSync(table: "drawers", values: row("same", .int(peer)), conflictColumns: ["id"])
        #expect(try await stored(base) == spanned | (1 << 26), "this device's bits, the peer's other bits")
        // Content kind (bits 6-11) changes: the masked bits arrive clear.
        _ = try await seam.rowStore.upsertSync(table: "drawers",
            values: row("same", .int(peer | (2 << 6))), conflictColumns: ["id"])
        #expect(try await stored(base).map { $0 & Self.mask } == 0, "changed kind owes the work again")
    }
}
