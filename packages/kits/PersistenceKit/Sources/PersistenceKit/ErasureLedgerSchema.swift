// ErasureLedgerSchema.swift
//
// The erasure ledger's schema declaration (append-only).

import Foundation

/// Schema declaration for the erasure ledger. Append-only: UPDATE
/// and DELETE throw `StorageError.appendOnlyViolation`.
public enum ErasureLedgerSchema {
    public static let ledgerTable = TableDeclaration(
        name: ErasureLedgerTables.ledger,
        columns: [
            .text("drawer_id"),
            .hlc("erased_hlc"),
        ],
        primaryKey: ["drawer_id"],
        appendOnly: true
    )
}
