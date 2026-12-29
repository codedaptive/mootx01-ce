import Foundation
import IntellectusLib
import SubstrateTypes
import SubstrateLib
import SubstrateKernel
import PersistenceKit

extension BundleStore {

    // MARK: - Per-corpus Merkle root

    /// Inserts and scrubs upsert the affected source's root, including NULL
    /// when no leaves remain. Use the caller's transaction to see its chunk
    /// writes, or the storage's own row store outside a transaction.
    func rollupCorpusMerkleRoot(sourceID: String, in rowStore: (any RowStore)? = nil) async throws {
        try await Self.rollupCorpusMerkleRoot(sourceID: sourceID, rows: rowStore ?? storage.rowStore)
    }

    /// Open supplies the stored value for comparison. A missing row is nil,
    /// distinct from the stored `.null` of a fully scrubbed source.
    static func rollupCorpusMerkleRoot(
        sourceID: String, rows store: any RowStore, stored: TypedValue? = nil
    ) async throws {
        let rootValue = try await corpusMerkleRootValue(sourceID: sourceID, rows: store)
        guard stored != rootValue else { return }
        _ = try await store.upsert(
            table: "corpus_metadata",
            values: [
                "source_id": .text(sourceID),
                "merkle_root": rootValue
            ],
            conflictColumns: ["source_id"]
        )
    }

    /// Returns the current per-corpus Merkle root for the given source.
    /// Returns `MerkleRoot.empty` if the corpus has no metadata row yet.
    public func corpusMerkleRoot(for sourceID: String) async throws -> MerkleRoot {
        let rows = try await storage.rowStore.query(
            table: "corpus_metadata",
            where: .eq(Column(table: "corpus_metadata", name: "source_id"), .text(sourceID)),
            orderBy: [],
            limit: 1,
            offset: nil
        )
        guard let row = rows.first,
              case .blob(let data) = row["merkle_root"],
              data.count == 32 else {
            return MerkleRoot.empty
        }
        return MerkleRoot(bytes: Array(data))
    }

    /// Returns the estate-level corpus Merkle root — the interior hash
    /// over all per-corpus roots. Returns `MerkleRoot.empty` when no
    /// corpora exist.
    public func globalCorpusMerkleRoot() async throws -> MerkleRoot {
        let rows = try await storage.rowStore.query(
            table: "corpus_metadata",
            where: nil,
            orderBy: [],
            limit: nil,
            offset: nil
        )
        var childHashes: [(UUID, ContentHash)] = []
        for row in rows {
            guard case .text(let sourceID) = row["source_id"] ?? .null else { continue }
            let corpusId = Self.corpusUUID(for: sourceID)
            let rootBytes: [UInt8]
            if case .blob(let data) = row["merkle_root"], data.count == 32 {
                rootBytes = Array(data)
            } else {
                rootBytes = MerkleRoot.empty.bytes
            }
            childHashes.append((corpusId, ContentHash(bytes: rootBytes)))
        }
        return MerkleHash.interior(childHashes: childHashes)
    }

    // MARK: - Merkle root recomputation

    /// Recompute every chunk source's root on open. Read metadata once and
    /// write only missing rows or roots that differ from the computed value.
    func recomputeAllCorpusMerkleRoots() async throws {
        let rows = storage.rowStore
        let metadata = try await rows.query(
            table: "corpus_metadata", where: nil, orderBy: [], limit: nil, offset: nil,
            columns: ["source_id", "merkle_root"])
        var stored: [String: TypedValue] = [:]
        for row in metadata {
            if case let .text(sourceID)? = row["source_id"] {
                stored[sourceID] = row["merkle_root"] ?? .null
            }
        }
        for sourceID in try await allSourceIDs() {
            try await Self.rollupCorpusMerkleRoot(sourceID: sourceID, rows: rows, stored: stored[sourceID])
        }
    }
}
