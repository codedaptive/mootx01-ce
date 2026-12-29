import PersistenceKit

extension VectorStore {

    static func exactKeys(from rows: [StorageRow]) throws -> Set<VectorExactKey> {
        var keys = Set<VectorExactKey>()
        for row in rows {
            guard case let .text(itemID) = row["item_id"] ?? .null else {
                throw SynapseKitError.decodingFailure("vectors row: item_id missing or not text")
            }
            guard case let .int(vectorIndex) = row["vector_index"] ?? .null,
                  vectorIndex >= 0, vectorIndex <= Int64(UInt32.max) else {
                throw SynapseKitError.decodingFailure(
                    "vectors row \(itemID): vector_index missing, not an integer or outside 0...\(UInt32.max)")
            }
            guard case let .text(modelID) = row["model_id"] ?? .null else {
                throw SynapseKitError.decodingFailure("vectors row \(itemID): model_id missing or not text")
            }
            keys.insert(VectorExactKey(itemID: itemID, vectorIndex: Int(vectorIndex), modelID: modelID))
        }
        return keys
    }
}
