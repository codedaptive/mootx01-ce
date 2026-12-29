// ErasureLedgerOps.swift
//
// The operations on the erasure ledger table.

import Foundation
import SubstrateTypes

// MARK: - Operations

/// Erasure ledger operations on a RowStore.
public enum ErasureLedgerOps {

    /// Record an erasure. The insert is case-exact: it throws
    /// `StorageError.duplicateKey` only when the same drawer_id text is
    /// already in the ledger, so a UUID stored in one letter case does not
    /// block the same UUID in the other.
    public static func recordErasure(
        rowStore: any RowStore,
        drawerId: String,
        erasedHlc: HLC
    ) async throws {
        _ = try await rowStore.insert(
            table: ErasureLedgerTables.ledger,
            values: [
                "drawer_id": .text(drawerId),
                "erased_hlc": .hlc(erasedHlc),
            ]
        )
    }

    /// Is this drawer_id in the erasure ledger? A row matches when its
    /// drawer_id is the text as given or, for UUID text, its all-uppercase or
    /// all-lowercase form. Any other text matches exactly, case-sensitive.
    public static func isErased(
        rowStore: any RowStore,
        drawerId: String
    ) async throws -> Bool {
        try await !candidateRows(rowStore: rowStore, spellings: RowKeyDerivation.idSpellings(fromText: drawerId)).isEmpty
    }

    /// The erasure entry for a drawer_id, if any, matched as `isErased`
    /// matches. When several spellings are stored, the text as given wins,
    /// then uppercase, then lowercase, whatever order the backend returns.
    public static func lookupErasure(
        rowStore: any RowStore,
        drawerId: String
    ) async throws -> ErasureLedgerEntry? {
        let spellings = RowKeyDerivation.idSpellings(fromText: drawerId)
        let entries = try await candidateRows(rowStore: rowStore, spellings: spellings)
            .compactMap(decodeEntry)
        for spelling in spellings {
            // Byte comparison: Swift `==` on String treats canonically
            // equivalent Unicode as equal, the ledger does not.
            if let entry = entries.first(where: { $0.drawerId.utf8.elementsEqual(spelling.utf8) }) {
                return entry
            }
        }
        return nil
    }

    // MARK: - Internal

    static func decodeEntry(_ row: StorageRow) -> ErasureLedgerEntry? {
        guard case .text(let id) = row["drawer_id"],
              case .hlc(let hlc) = row["erased_hlc"]
        else { return nil }
        return ErasureLedgerEntry(drawerId: id, erasedHlc: hlc)
    }

    /// The ledger rows whose drawer_id is one of `spellings`: at most three.
    private static func candidateRows(
        rowStore: any RowStore,
        spellings: [String]
    ) async throws -> [StorageRow] {
        try await rowStore.query(
            table: ErasureLedgerTables.ledger,
            where: .in(
                Column(table: ErasureLedgerTables.ledger, name: "drawer_id"),
                spellings.map { .text($0) }
            ),
            orderBy: [],
            limit: nil,
            offset: nil
        )
    }
}
