import Foundation

extension ResidentArrayStore {
    // MARK: - Key encode/decode

    /// Encode a VectorRecordKey as:
    ///   4B LE length of item_id UTF-8 | item_id bytes
    ///   4B LE vector_index
    ///   4B LE length of model_id UTF-8 | model_id bytes
    ///   4B LE length of model_version UTF-8 | model_version bytes
    static func encodeKey(_ key: VectorRecordKey, into data: inout Data) {
        let itemIDBytes = Array(key.itemID.utf8)
        data.appendLE32(UInt32(itemIDBytes.count))
        data.append(contentsOf: itemIDBytes)
        data.appendLE32(key.vectorIndex)
        let modelIDBytes = Array(key.modelID.utf8)
        data.appendLE32(UInt32(modelIDBytes.count))
        data.append(contentsOf: modelIDBytes)
        let modelVersionBytes = Array(key.modelVersion.utf8)
        data.appendLE32(UInt32(modelVersionBytes.count))
        data.append(contentsOf: modelVersionBytes)
    }

    /// Decode one VectorRecordKey from the sidecar binary format at `offset`.
    /// Returns (key, bytes consumed).
    ///
    /// The `intern` closure deduplicates modelID and modelVersion strings
    /// which repeat for every slot in a partition. itemID is NOT interned:
    /// it repeats only across one item's vectors (several vectorIndex slots),
    /// not across the whole array.
    static func decodeKey(
        _ data: Data, at offset: Int,
        intern: ((String) -> String)? = nil
    ) throws -> (VectorRecordKey, Int) {
        var pos = offset

        func readString() throws -> String {
            guard pos + 4 <= data.count else {
                throw SynapseKitError.decodingFailure(
                    "ResidentArrayStore.decodeKey: truncated at string length (pos=\(pos))")
            }
            let len = Int(data.readLE32(at: pos)); pos += 4
            guard pos + len <= data.count else {
                throw SynapseKitError.decodingFailure(
                    "ResidentArrayStore.decodeKey: truncated in string body len=\(len) pos=\(pos)")
            }
            guard let s = String(bytes: data[pos..<(pos + len)], encoding: .utf8) else {
                throw SynapseKitError.decodingFailure(
                    "ResidentArrayStore.decodeKey: invalid UTF-8 at pos=\(pos)")
            }
            pos += len
            return s
        }

        let itemID = try readString()
        guard pos + 4 <= data.count else {
            throw SynapseKitError.decodingFailure(
                "ResidentArrayStore.decodeKey: truncated at vectorIndex")
        }
        let vectorIndex = data.readLE32(at: pos); pos += 4
        let rawModelID = try readString()
        let rawModelVersion = try readString()

        // Intern modelID/modelVersion — these repeat for every slot in
        // the same partition. itemID is not interned: it repeats only
        // across one item's vectorIndex slots.
        let modelID = intern?(rawModelID) ?? rawModelID
        let modelVersion = intern?(rawModelVersion) ?? rawModelVersion

        let key = VectorRecordKey(itemID: itemID,
                                  vectorIndex: vectorIndex,
                                  modelID: modelID,
                                  modelVersion: modelVersion)
        return (key, pos - offset)
    }
}
