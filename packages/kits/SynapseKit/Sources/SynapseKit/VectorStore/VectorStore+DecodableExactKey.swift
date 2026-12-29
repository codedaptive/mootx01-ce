import PersistenceKit

extension VectorStore {

    static func decodableExactKey(from row: StorageRow) -> VectorExactKey? {
        guard case let .text(itemID)? = row["item_id"],
              case let .int(vectorIndex)? = row["vector_index"],
              vectorIndex >= 0, vectorIndex <= Int64(UInt32.max),
              case let .text(modelID)? = row["model_id"] else { return nil }
        return VectorExactKey(itemID: itemID, vectorIndex: Int(vectorIndex), modelID: modelID)
    }
}
