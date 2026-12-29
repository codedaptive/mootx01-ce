// InboundSyncStorage+EraseRefusals.swift
//
// The refusal details the seam throws for S-3 and R-7 (a peer's erase, a write
// to an erased drawer, an erase that cannot be ledgered).

import Foundation

extension InboundSyncStorage {

    /// The detail of the `StorageError.constraintViolation` the seam throws
    /// when a peer's tombstone or expunge reaches a drawer this device knows
    /// was ever accepted (LOCUSKIT_SPEC § S-3). Identical to
    /// Rust `inbound_sync::EVER_ACCEPTED_ERASE_REFUSAL`. The engines log a
    /// refused record's table and key only, never this text.
    public static let everAcceptedEraseRefusal =
        "S-3: a peer's erase of a drawer that was ever accepted is refused"

    /// The detail of the `StorageError.constraintViolation` the seam throws
    /// when an inbound sync write (`insertSync` / `upsertSync`) reaches a
    /// drawer this device has erased (LOCUSKIT_SPEC § R-7): its id, in any
    /// spelling, is in `erasure_ledger`, or a held drawers row with that id is
    /// tombstoned (state tombstoned, or `tombstonedAt` set). Identical bytes to
    /// Rust `inbound_sync::ERASED_DRAWER_WRITE_REFUSAL`. The engines log a
    /// refused record's table and key only, never this text.
    public static let erasedDrawerWriteRefusal = "R-7: a write to an erased drawer is refused"

    /// The detail of the `StorageError.constraintViolation` the seam throws
    /// when a peer's erase must be recorded in `erasure_ledger` (an inbound
    /// drawers row with an erase marker, or a peer's tombstone of a tombstoned
    /// drawer) and the estate's manifest has no readable `estate_uuid` to key
    /// the ledger entry's HLC on (LOCUSKIT_SPEC § R-7). The check runs before
    /// anything is written, so nothing is. Identical bytes to Rust
    /// `inbound_sync::ERASE_LEDGER_NO_ESTATE_REFUSAL`. The engines log a
    /// refused record's table and key only, never this text.
    public static let eraseLedgerNoEstateRefusal =
        "R-7: a peer's erase cannot be ledgered: the estate has no readable estate_uuid"
}
