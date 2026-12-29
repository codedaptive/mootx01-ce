import Foundation
import LocusKit
import PersistenceKit

extension MatrixRecordStore {
    /// Removes one generation of one estate: its cells, then its metadata row.
    /// Set-based: one delete statement per table rather than one per cell, so
    /// the cost of retiring a generation does not grow with round trips.
    /// The caller supplies the row store, normally a transaction's, and decides
    /// whether the generation may go.
    static func deleteGeneration(in rows: any RowStore, estateID: UUID, generation: String) async throws {
        for table in ["matrix_cells", "matrix_generations"] {
            _ = try await rows.delete(table: table, where: .and([
                .idEq(Column(table: table, name: "estate_id"), estateKey(estateID)),
                .eq(Column(table: table, name: "generation"), .text(generation))
            ]))
        }
    }
}
