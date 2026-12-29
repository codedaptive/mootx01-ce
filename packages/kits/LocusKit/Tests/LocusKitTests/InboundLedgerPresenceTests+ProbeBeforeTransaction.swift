// InboundLedgerPresenceTests+ProbeBeforeTransaction.swift
// InboundLedgerPresenceTests: G4, the probe runs before the transaction, never inside it.

import Foundation
import PersistenceKit
import PersistenceKitInMemory
import SubstrateTypes
import Testing
@testable import LocusKit

extension InboundLedgerPresenceTests {
    // MARK: G4: the probe runs before the transaction, never inside it

    @Test("G4: a caller's block, a direct write and a direct tombstone probe the ledger before the transaction opens",
          arguments: Entry.allCases)
    func probeRunsBeforeTheTransaction(entry: Entry) async throws {
        let ledger = "tableExists \(Self.ledger)"
        let writer = try await ProbeStorage(schema: schema(ledger: true))
        try await upsertSync(writer, entry, drawer("live", "a live drawer"))
        #expect(writer.log.calls == [ledger, "begin", "end"], "\(entry): write")

        let deleter = try await ProbeStorage(schema: schema(ledger: true))
        // A live row: its tombstone owes no ledger entry, so the schema's
        // missing manifest is never read.
        _ = try await deleter.base.rowStore.insert(table: "drawers", values: drawer("live", "a live drawer"))
        #expect(try await deleteSync(deleter, entry, key("live")) == 1, "\(entry): tombstone deletes")
        #expect(deleter.log.calls == [ledger, "begin", "deleteSync drawers", "end"], "\(entry): tombstone")
    }

    @Test("G4: a failed probe refuses a drawer write and a drawer tombstone with its error, nothing written",
          arguments: Entry.allCases)
    func failedProbeRefusesTheWrite(entry: Entry) async throws {
        let probeError = StorageError.backendError(underlying: "catalog probe failed")
        let base = try await ProbeStorage(schema: schema(ledger: true), probe: .fail(probeError))
        await expectThrows(probeError, "\(entry): write") {
            try await upsertSync(base, entry, drawer("live", "a live drawer"))
        }
        #expect(try await count(base) == 0, "\(entry): nothing written")

        _ = try await base.base.rowStore.insert(table: "drawers", values: drawer("gone", "", tombstoned: true))
        await expectThrows(probeError, "\(entry): tombstone") {
            _ = try await deleteSync(base, entry, key("gone"))
        }
        #expect(try await count(base) == 1, "\(entry): the row stays")
        #expect(!base.log.calls.contains("deleteSync drawers"), "\(entry): no delete reached the base")
        if !inTransaction(entry) {
            #expect(!base.log.calls.contains("begin"), "\(entry): no transaction opened")
        }

        // A non-drawers write in the same block does not read the ledger, so
        // the failed probe does not refuse it.
        try await upsertSync(base, entry, ["id": .text("n"), "body": .text("a note")], table: "notes")
        #expect(try await count(base, "notes") == 1, "\(entry): the note is written")
    }

    /// The outcome of one sync call made inside a caller's block.
    private enum Outcome: Equatable, Sendable {
        case done
        case failed(StorageError)
    }

    private func outcome(_ body: () async throws -> Void) async -> Outcome {
        do { try await body(); return .done } catch let error as StorageError { return .failed(error) } catch {
            return .failed(.backendError(underlying: "not a StorageError: \(error)"))
        }
    }

    @Test("G4: inside one caller's block whose probe failed, the drawer write and tombstone are refused, the block catches them, writes a note and commits",
          arguments: [Entry.seamTransaction, Entry.ceilingTransaction])
    func failedProbeInsideABlockRefusesOnlyItsDrawerWrites(entry: Entry) async throws {
        let probeError = StorageError.backendError(underlying: "catalog probe failed")
        let base = try await ProbeStorage(schema: schema(ledger: true), probe: .fail(probeError))
        _ = try await base.base.rowStore.insert(table: "drawers", values: drawer("gone", "", tombstoned: true))
        let live = drawer("live", "a live drawer")
        let gone = key("gone")
        let outcomes: [Outcome] = try await wrapper(base, entry).transaction(isolation: .serializable) { txn in
            let written = await outcome { _ = try await txn.rowStore.upsertSync(table: "drawers", values: live,
                                                                                 conflictColumns: ["id"]) }
            let deleted = await outcome { _ = try await txn.rowStore.deleteSync(table: "drawers", where: gone) }
            _ = try await txn.rowStore.upsertSync(table: "notes", values: ["id": .text("n"), "body": .text("a note")],
                                                  conflictColumns: ["id"])
            return [written, deleted]
        }
        #expect(outcomes == [.failed(probeError), .failed(probeError)],
                "\(entry): the drawer write and the tombstone are refused with the probe's error")
        #expect(try await count(base, "notes") == 1, "\(entry): the note written in the same block is committed")
        let liveRows = try await base.base.rowStore.query(table: "drawers", where: key("live"), orderBy: [],
                                                          limit: nil, offset: nil)
        #expect(liveRows.isEmpty, "\(entry): no drawer row was written")
        #expect(try await count(base) == 1, "\(entry): the gone row stays")
        #expect(!base.log.calls.contains("deleteSync drawers"), "\(entry): no delete reached the base")
    }
}
