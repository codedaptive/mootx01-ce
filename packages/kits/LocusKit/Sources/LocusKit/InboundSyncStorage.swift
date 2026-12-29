// InboundSyncStorage.swift
//
// LocusKit's inbound sync seam: a `Storage` wrapper that applies LocusKit's
// rules for rows a peer sends, on every sync-tagged write (`insertSync` /
// `upsertSync`, on the storage and inside its transactions) and on a peer's
// tombstone of a drawer (`deleteSync`, rules 5 and 6c), and forwards everything
// else unchanged.
//
// The rules (LOCUSKIT_SPEC § INBOUND_DEVICE_LOCAL_BITS, § FACT_SOURCE_REGRADE),
// in the order they apply to one inbound row:
// 1. The source re-grade the row carries is decided from the stored row,
//    before the write (`regradePlan`). On drawers and kg_facts an
//    `adjectiveBitmap` of any type other than int or bitmap is refused, and so
//    is one whose sensitivity field is not one of the four tiers, whose trust
//    field is not a declared trust raw (0-6), or that is secret and public
//    together, I-22 (`FactSourceRegrade.readableAdjective`). Tunnels get the
//    same four refusals (LOCUSKIT_SPEC § FACT_SOURCE_REGRADE, Receiver,
//    Tunnels), and an `adjectiveBitmap` sent under another letter case is
//    refused.
// 2. The device-local operational bits are recomputed
//    (`InboundDeviceLocalBits`): the masked drawer bits and kg_facts bit
//    14 describe work done on this device, so a peer's value never sets them.
// 3. A kg_facts row arriving for the first time is filed under the stricter
//    of its sent access and its held source's
//    (`FactSourceRegrade.normalizedArrival`); an accepted row that this
//    tightens is filed contested, with its own demotion event
//    (LOCUSKIT_SPEC § FACT_SOURCE_REGRADE, Scope, Accepted facts).
//    The same rule records the row's filed-access floor (operational bits
//    17-36): the stricter of the sender's floor and the fields it is filed
//    stricter than its held source (LOCUSKIT_SPEC § FACT_SOURCE_REGRADE,
//    Floor, Arrived); an upsert of a held
//    kg_facts row keeps the held floor and is raised to it.
// 4. The row is written through the sync-tagged write, so the rewrite is
//    never echoed back to the peer; a re-grade from step 1 re-derives this
//    device's copies of the drawer's facts in the same transaction.
// 5. S-3 at the seam (LOCUSKIT_SPEC § S-3 protects the row, At the sync
//    seam), checked
//    inside the write's transaction before step 4 writes: a peer's erase of a
//    drawer this device knows was ever accepted (accepted now, bit 31, or an
//    accepted state in this device's audit trail) is refused. A peer's erase
//    is either a tombstone (`deleteSync`, a hard delete) or an inbound drawer
//    row that carries an erase marker: a tombstoned state (a peer's expunge)
//    or a non-null `tombstonedAt`. The held drawer is read by every spelling
//    of the sent id. The refusal is a thrown
//    `StorageError.constraintViolation` carrying
//    `InboundSyncStorage.everAcceptedEraseRefusal`, so the engine's per-record
//    catch counts it as a conflict and nothing, the tombstone HLC included,
//    is written. An erase-marker row that S-3 and R-7 admit is written and
//    its id is recorded in `erasure_ledger` in the same transaction (rule 6).
// 6. R-7 at the seam (LOCUSKIT_SPEC § R-7), checked inside the same
//    transaction before S-3 and before step 4 writes. Four parts:
//    a. Write refusal: every inbound drawers row (`insertSync` /
//       `upsertSync`) takes the transaction, and the write is refused when
//       the drawer was erased on this device: its id, by every spelling, is
//       in `erasure_ledger` (the local expunge records it there, and so does
//       an applied peer erase, below), or a held drawers row with that id is
//       tombstoned (state tombstoned or `tombstonedAt` set, as a peer's erase
//       leaves it). The refusal does not read the engine's HLC, which is
//       record metadata, not a drawers column: a newer peer copy and an erase
//       marker for the erased drawer are refused alike. It is a thrown
//       `StorageError.constraintViolation` carrying
//       `InboundSyncStorage.erasedDrawerWriteRefusal`, a per-record conflict
//       to the engines, and nothing is written.
//    b. Erase wins: an applied peer erase (an inbound drawers row with an
//       erase marker that passes (a) and S-3) records the sent id in
//       `erasure_ledger`, in the same transaction as the write, with an HLC
//       from the estate's clock keyed on the manifest `estate_uuid`; so does an
//       erase marker for a drawer with no row here. The ledger entry outlives
//       the row, so a pre-erase copy is refused after the row is gone.
//    c. Tombstone of an erased drawer: a tombstone (`deleteSync`) is not a
//       content write, so (a) does not refuse it and it can remove a
//       tombstoned row. Before it does, every matched row that is tombstoned
//       has its stored id recorded in `erasure_ledger`, unless the ledger
//       already holds it. A row tombstoned by a peer's erase with no entry
//       would otherwise leave nothing to refuse a pre-erase copy. A live row a
//       tombstone deletes is not ledgered.
//    d. Refusals of a ledger entry, decided before anything is written: an
//       id that is neither text nor uuid cannot be held under the key (a)
//       reads, and is a `StorageError.typeMismatch` on `id`, expected text;
//       an estate with no readable `estate_uuid` cannot stamp the entry, and
//       is a `constraintViolation` carrying
//       `InboundSyncStorage.eraseLedgerNoEstateRefusal`.
//    e. A storage with no `erasure_ledger` table (the seam wraps any base)
//       holds no ledger: no drawer reads as ledgered, nothing is recorded,
//       and the tombstone check still runs. Whether the table is there is
//       asked of the base (`Storage.tableExists`) once, before the write's
//       or delete's transaction opens, never inside it: on PostgreSQL the
//       probe takes a second pool connection and reads another snapshot.
//       The answer is carried into the transaction (`InboundScope`). No
//       error text is read (settled rule S-205): with the table present,
//       every ledger read error propagates and refuses the write, and a
//       probe that fails refuses it too, with nothing written. Every
//       backend, PostgreSQL included, takes the same rule.
//
// Why a wrapper of its own: the rules hold for any storage an engine is
// handed, with or without a sensitivity ceiling. `SensitivityFilteredStorage`
// builds its row store and transactions over an `InboundSyncStorage`, so its
// ceiling gate runs first and an admitted row then meets these rules. The
// ceiling refuses on every table, so on proposals, associations and
// learned_references, which these rules do not read, it is the only refusal of
// an `adjectiveBitmap` with an undeclared value or I-22 (LOCUSKIT_SPEC §
// FACT_SOURCE_REGRADE, Receiver, The ceiling, both ports). Every
// composition is designed to pass `SensitivityFilteredStorage`, optionally
// under `DerivationSyncStorage`, so hook writes also reach the filtered observer.
// No test scans the sources for every `engine.enable` call:
// `InboundSyncSiteTests` exercises a source tracer on supplied examples, and
// that tracer rejects a bare `InboundSyncStorage` except at a file on its
// allow-list, which is empty.

import Foundation
import MootProductIdentity
import OSLog
import PersistenceKit
import SubstrateTypes

public final class InboundSyncStorage: Storage, @unchecked Sendable {
    let base: any Storage
    let now: @Sendable () -> Date

    public init(wrapping base: any Storage, now: @escaping @Sendable () -> Date) {
        self.base = base
        self.now = now
    }
}
