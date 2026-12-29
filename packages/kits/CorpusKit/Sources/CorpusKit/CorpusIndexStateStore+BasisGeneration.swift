import Foundation
import PersistenceKit

extension CorpusIndexStateStore {

    // MARK: - Global basis-generation counter

    /// Read the current global basis-generation value (0–15).
    /// Returns 0 when the singleton row does not exist yet (first open
    /// before any retrain).
    public func basisGeneration() async throws -> Int64 {
        try await basisGeneration(from: storage.rowStore)
    }

    /// Read the generation through the caller's row store, defaulting missing or noninteger values to zero.
    func basisGeneration(from rowStore: any RowStore) async throws -> Int64 {
        let rows = try await rowStore.query(
            table: "corpus_bitmap_generation",
            where: .eq(Column(table: "corpus_bitmap_generation", name: "singleton_id"), .int(1)),
            orderBy: [], limit: 1, offset: nil)
        guard let row = rows.first, case let .int(gen)? = row["basis_generation"] else {
            return 0
        }
        return gen
    }

    /// Increment the global basis-generation counter, wrapping at 16.
    /// Returns the NEW generation value. Called by the engine after each
    /// basis retrain. When the counter wraps to 0 (generation reaches 15
    /// then rolls over), ALL content rows' coverage bits become stale by
    /// generation mismatch — the engine triggers the wraparound full-sweep.
    @discardableResult
    public func incrementBasisGeneration() async throws -> Int64 {
        try await incrementBasisGeneration(into: storage.rowStore)
    }

    /// Read and increment the generation counter modulo 16 through the caller's row store.
    @discardableResult
    func incrementBasisGeneration(into rowStore: any RowStore) async throws -> Int64 {
        let current = try await basisGeneration(from: rowStore)
        let next = (current + 1) % indexGenerationModulus
        _ = try await rowStore.upsert(
            table: "corpus_bitmap_generation",
            values: [
                "singleton_id": .int(1),
                "basis_generation": .int(next)
            ],
            conflictColumns: ["singleton_id"])
        return next
    }

    /// Reset the global basis-generation counter to 0 and clear all
    /// coverage bits and generation stamps from every content row.
    ///
    /// This is the wraparound "full sweep" invoked when the counter wraps
    /// from 15 back to 0 (see BITMAP_LAYOUT.md §Wraparound). The sweep is
    /// O(n) in the row count but is expected to be rare (once every 16
    /// basis retrains). After the sweep, the first backfill pass re-stamps
    /// coverage + generation for each row under the new generation=0 counter.
    public func resetGenerationSweep() async throws {
        try await resetGenerationSweep(into: storage.rowStore)
    }

    /// Reset the counter, then read and clear coverage and generation bits on the caller's row store.
    /// The sweep opens no transaction; rollback depends on the caller's transaction.
    func resetGenerationSweep(into rowStore: any RowStore) async throws {
        // Reset the singleton counter to 0.
        _ = try await rowStore.upsert(
            table: "corpus_bitmap_generation",
            values: ["singleton_id": .int(1), "basis_generation": .int(0)],
            conflictColumns: ["singleton_id"])
        // Clear coverage_mask (bits 4–11) and basis_generation (bits 12–15) from
        // every content row. O(n) scan; rare in practice.
        let all = try await allStates(from: rowStore)
        for state in all {
            let cleared = state.clearingCoverageAndGeneration()
            guard cleared != state.operationalBitmap else { continue }
            _ = try await rowStore.update(
                table: "corpus_index_state",
                values: ["operational_bitmap": .bitmap(cleared)],
                where: .eq(Column(table: "corpus_index_state", name: "content_id"),
                           .text(state.contentID)))
        }
    }
}
