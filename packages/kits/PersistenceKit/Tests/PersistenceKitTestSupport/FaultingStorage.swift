// FaultingStorage.swift
//
// Test-support: a forwarding Storage decorator that faults one table's
// query path on demand, and can park the first write to one table
// (`WriteHold`) so a test can hold a caller's transaction block open.
//
// ## Purpose
//
// Several GLK verbs perform a "fail-closed pre-read" before their main
// operation: they query a specific table (e.g. "drawers" in `expunge`,
// "kg_facts" in `retireKGFact`) and surface any thrown read error as a
// `VerbError.underlyingEstateFailure`. Nothing currently tests that
// thrown-error branch because the InMemoryStorage backend never throws.
//
// `FaultCell`, `FaultingRowStore`, and `FaultingStorage` together provide
// a minimal seam: arm the cell for a target table, call the verb, and the
// query for that table throws the injected error. Disarm to restore normal
// behaviour and verify the row survived.
//
// ## Usage
//
//     let storage = InMemoryStorage(configuration: config)
//     _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: Date())
//     let cell = FaultCell(table: "drawers")
//     let faulting = FaultingStorage(wrapping: storage, cell: cell)
//     let handle = try await kit.open(storage: faulting, owner: owner)
//     // ... seed a row ...
//     cell.arm(.backendUnavailable(reason: "INJECTED_FAULT"))
//     // call verb — expect VerbError.underlyingEstateFailure
//     cell.disarm()
//     // verify row survived
//
// ## Forwarding contract
//
// Every Storage and RowStore method except `rowStore.query` (for the armed
// table) is forwarded unchanged to the wrapped backend. The decorator is
// transparent until armed.
//
// ## Transactions
//
// `transaction(_:_:)` hands the block a `FaultingRowStore` over the inner
// transaction's own row store, as a decorator must (PERSISTENCEKIT_SPEC B-2a):
// the armed query fault and the `WriteHold` apply inside a block exactly as
// they do through `rowStore`.

import Foundation
import PersistenceKit

// MARK: - FaultingStorage

/// A forwarding `Storage` decorator that injects a query fault on demand.
///
/// Every method is forwarded to the wrapped backend. The exceptions are
/// `rowStore` and a transaction block's row store, which are
/// `FaultingRowStore`s that intercept `query` calls for the armed table.
public final class FaultingStorage: Storage, @unchecked Sendable {

    let inner: any Storage
    let cell: FaultCell
    let hold: WriteHold?

    /// Wrap `inner` with a fault cell targeting a single table.
    ///
    /// - Parameters:
    ///   - inner: The real storage backend. Must already have been opened
    ///     (or will be opened through this wrapper via `open(schema:)`).
    ///   - cell: The `FaultCell` the caller uses to arm/disarm the fault.
    ///     `FaultingStorage` holds a reference; arm/disarm through the
    ///     same `FaultCell` instance the test holds.
    ///   - hold: Optional `WriteHold` that parks the first write to its
    ///     table, so a test can hold a caller's transaction block open.
    public init(wrapping inner: any Storage, cell: FaultCell, hold: WriteHold? = nil) {
        self.inner = inner
        self.cell = cell
        self.hold = hold
    }

    // MARK: Storage requirements — forwarded to `inner`

    public var configuration: EstateConfiguration { inner.configuration }
    public var encryptionPending: Bool { inner.encryptionPending }

    /// Returns a `FaultingRowStore` that intercepts queries for the armed
    /// table. All writes and queries for other tables pass through unchanged.
    public var rowStore: any RowStore {
        FaultingRowStore(wrapping: inner.rowStore, cell: cell, hold: hold)
    }

    public var blobStore: any BlobStore { inner.blobStore }
    public var auditLog: any AuditLog { inner.auditLog }
    public var observer: any StorageObserver { inner.observer }
}
