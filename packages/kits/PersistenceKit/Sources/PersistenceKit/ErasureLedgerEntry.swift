// ErasureLedgerEntry.swift
//
// A row of the grow-only erasure ledger.
//
// Records THAT a drawer was erased, never the content. The table
// is append-only: once a drawer_id is in the ledger, it stays.
// GC-pinned and replicated like other skeleton rows.

import Foundation
import SubstrateTypes

/// A row in the `erasure_ledger` table.
public struct ErasureLedgerEntry: Sendable, Equatable {
    public let drawerId: String
    public let erasedHlc: HLC

    public init(drawerId: String, erasedHlc: HLC) {
        self.drawerId = drawerId
        self.erasedHlc = erasedHlc
    }
}
