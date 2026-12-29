import Foundation
import os
import PersistenceKit
import SubstrateKernel
import SubstrateLib
import SubstrateTypes

extension FactSourceRegrade {
    /// The columns the inbound rules read by name. SQLite matches column names
    /// ignoring case, and a peer chooses the keys it sends, so a key equal to
    /// one of these ignoring case but not exactly would be stored under the
    /// real column while every rule that reads the exact name skips it.
    static let governedColumns = ["id", "sourceDrawerID", "adjectiveBitmap", "operationalBitmap", "content"]
    /// The column the inbound rules read by name on a tunnels row: the access
    /// fields the seam refuses undeclared values of.
    static let tunnelGovernedColumns = ["adjectiveBitmap"]

    /// Refuses an inbound drawers or kg_facts row that sends a governed column
    /// (`governedColumns`), or a tunnels row that sends `adjectiveBitmap`, under
    /// another letter case (`constraintViolation` naming the column, never the
    /// value or the key the peer sent).
    static func refuseCaseVariantColumns(table: String, _ values: [String: TypedValue]) throws {
        let governed: [String]
        switch table {
        case "drawers", "kg_facts": governed = governedColumns
        case "tunnels": governed = tunnelGovernedColumns
        default: return
        }
        for key in values.keys {
            // ASCII folding only, to match SQLite's column-name folding and the
            // Rust port's `eq_ignore_ascii_case`.
            for column in governed
            where key != column && key.allSatisfy(\.isASCII) && key.lowercased() == column.lowercased() {
                throw StorageError.constraintViolation(detail: "\(column): sent under another letter case")
            }
        }
    }
}
