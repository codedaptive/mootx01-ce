import Foundation
import IntellectusLib
import SubstrateTypes
import SubstrateLib
import SubstrateKernel
import PersistenceKit

extension BundleStore {

    /// Return the set of all distinct `source_id` values currently in the
    /// chunks table.
    ///
    /// Used by `reindexMissing` to identify which drawers already have at least
    /// one chunk and therefore do not need to be enqueued for re-encoding.
    /// The query is a full-table scan over the source_id index, but it is only
    /// called in maintenance/admin contexts (not on hot paths).
    public func allSourceIDs(asOf: AsOfCoordinate? = nil) async throws -> Set<String> {
        let rows = try await storage.rowStore.query(
            table: "chunks",
            where: nil,
            orderBy: [],
            limit: nil,
            offset: nil,
            asOf: asOf
        )
        var ids = Set<String>()
        for row in rows {
            if case let .text(sourceID) = row["source_id"] ?? .null {
                ids.insert(sourceID)
            }
        }
        return ids
    }

    /// Chunk UUID → source_id pairs, one per row of the `chunks` table whose `id`
    /// decodes as a UUID and whose `source_id` is text; a row failing either decode
    /// is skipped.
    ///
    /// Used by `Corpus.init` to warm-load `chunkSourceMap` on open. The query has
    /// no predicate and no column list, so it reads full chunk rows, body text
    /// included, and keeps only `id` and `source_id`. Rows for removed sources are
    /// returned too, unfiltered: `Corpus.init` inserts every pair into
    /// `chunkSourceMap`. Ordering is unspecified (the join key lookup
    /// is O(1) per UUID regardless of order).
    public func chunkSourcePairs() async throws -> [(id: UUID, sourceID: String)] {
        // No orderBy: the result order is not used. Full rows are read (no column list).
        let rows = try await storage.rowStore.query(
            table: "chunks",
            where: nil,
            orderBy: [],
            limit: nil,
            offset: nil
        )
        var pairs: [(id: UUID, sourceID: String)] = []
        pairs.reserveCapacity(rows.count)
        for row in rows {
            // Tolerate both `.uuid` (InMemory backend) and `.text` UUID string (SQLite
            // backend) — the same primitive-tolerance discipline all BundleStore decoders use.
            let maybeID: UUID?
            switch row["id"] ?? .null {
            case .uuid(let u):    maybeID = u
            case .text(let s):   maybeID = UUID(uuidString: s)
            default:             maybeID = nil
            }
            guard let id = maybeID,
                  case let .text(sourceID) = row["source_id"] ?? .null else { continue }
            pairs.append((id: id, sourceID: sourceID))
        }
        return pairs
    }

    /// Every persisted chunk stamp as (physical time, logical count), read from
    /// the full-width columns: the chunk half of the chunk clock seed input
    /// (`Corpus` open adds the erasure stamps and runs `selectChunkSeed`). The
    /// packed `hlc` is never read: it keeps 40 bits of physical time. A row
    /// whose columns are not integers in range contributes nothing. No clock
    /// lock spans this read.
    func seedStamps() async throws -> [(physical: Int64, logical: Int32)] {
        let rows = try await storage.rowStore.query(
            table: "chunks", where: nil, orderBy: [], limit: nil, offset: nil,
            columns: ["physical_time", "logical_count"])
        return seedPairs(rows)
    }
}
