import Foundation
import IntellectusLib
import SubstrateTypes
import SubstrateLib
import SubstrateKernel
import PersistenceKit

extension BundleStore {
    /// A scrubbed chunk contributes no leaf. Nonempty text without a stored
    /// hash still contributes the leaf computed from that text.
    static func corpusMerkleRootValue(sourceID: String, rows: any RowStore) async throws -> TypedValue {
        let chunks = try await rows.query(
            table: "chunks",
            where: .eq(Column(table: "chunks", name: "source_id"), .text(sourceID)),
            orderBy: [], limit: nil, offset: nil)
        var childHashes: [(UUID, ContentHash)] = []
        for row in chunks {
            guard let chunkId = Self.decodeRowUUID(row["id"]) else { continue }
            let contentHash: ContentHash
            let text: String
            if case .text(let t) = row["text"] ?? .null {
                text = t
            } else {
                text = ""
            }

            if case .blob(let data) = row["content_hash"], data.count == 32 {
                contentHash = ContentHash(bytes: Array(data))
            } else if Self.isNullValue(row["content_hash"]) && text.isEmpty {
                continue
            } else {
                contentHash = MerkleHash.leaf(
                    drawerId: chunkId,
                    content: Array(text.utf8),
                    vectors: []
                )
            }
            childHashes.append((chunkId, contentHash))
        }
        return childHashes.isEmpty
            ? .null
            : .blob(Data(MerkleHash.interior(childHashes: childHashes).bytes))
    }
}
