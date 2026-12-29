// InboundDeviceLocalBitsTests+NoSensitivityCeiling.swift
// InboundDeviceLocalBitsTests: the rule's own wrapper, with no sensitivity ceiling and under one.

import Foundation
import PersistenceKit
import PersistenceKitInMemory
import Testing
@testable import LocusKit

extension InboundDeviceLocalBitsTests {
    // MARK: No sensitivity ceiling (the rule's own wrapper)

    @Test("storage built without a sensitivity ceiling still applies the rule, on the storage and in a block")
    func storageWithoutACeilingStillAppliesTheRule() async throws {
        let (base, _) = try await minimal()
        let seam = InboundSyncStorage(wrapping: base, now: TestInstant.clock)
        // A new row with the peer's bits 27-29: they arrive clear, the work owed here.
        _ = try await seam.rowStore.insertSync(table: "drawers", values: row("hello", .bitmap(Self.mask | (1 << 26))))
        #expect(try await stored(base) == 1 << 26, "bits 27-29 arrive clear; other bits kept")
        // Inside a transaction block: this device's bits stay for the same content.
        let spanned = DrawerFeatureFlags.spanIndexed.rawValue
        _ = try await base.rowStore.update(table: "drawers", values: ["operationalBitmap": .bitmap(spanned)],
                                           where: .eq(Column(table: "drawers", name: "id"), .text("d1")))
        try await seam.transaction(isolation: .serializable) { txn in
            _ = try await txn.rowStore.upsertSync(table: "drawers", values: self.row("hello", .bitmap(0)),
                                                  conflictColumns: ["id"])
        }
        #expect(try await stored(base) == spanned, "same content keeps this device's bit 27 in a block")
        // The refusal holds without a ceiling too.
        await #expect(throws: StorageError.self) {
            _ = try await seam.rowStore.upsertSync(table: "drawers", values: self.row("hello", .text("x")),
                                                   conflictColumns: ["id"])
        }
        // Caller-initiated writes are not inbound rows: they pass unchanged.
        _ = try await seam.rowStore.upsert(table: "drawers", values: row("hello", .bitmap(Self.mask)),
                                           conflictColumns: ["id"])
        #expect(try await stored(base) == Self.mask, "a local write is not rewritten")
    }

    @Test("a sensitivity ceiling over an InboundSyncStorage applies the rule beneath it and gates first")
    func ceilingOverAnInboundStorageKeepsOrder() async throws {
        let (base, _) = try await minimal()
        let inbound = InboundSyncStorage(wrapping: base, now: TestInstant.clock)
        let ceiling = SensitivityFilteredStorage(over: inbound)
        _ = try await ceiling.rowStore.insertSync(table: "drawers", values: row("hello", .bitmap(Self.mask)))
        #expect(try await stored(base).map { $0 & Self.mask } == 0, "the rule applies under the ceiling")
        var secret = row("hello", .text("unreadable"))
        secret["adjectiveBitmap"] = .bitmap(48 << 6)
        await #expect(throws: SensitivityCeilingError.self) {
            _ = try await ceiling.rowStore.upsertSync(table: "drawers", values: secret, conflictColumns: ["id"])
        }
    }
}
