import Foundation

extension ResidentArrayStore {
    // MARK: - Partition index encode/decode

    /// Encode the model partition index as:
    ///   4B LE entry count
    ///   For each entry:
    ///     4B LE model_id length | model_id bytes
    ///     4B LE range.lowerBound | 4B LE range.upperBound
    static func encodePartitions(_ partitions: [ModelPartitionEntry], into data: inout Data) {
        data.appendLE32(UInt32(partitions.count))
        for p in partitions {
            let midBytes = Array(p.modelID.utf8)
            data.appendLE32(UInt32(midBytes.count))
            data.append(contentsOf: midBytes)
            data.appendLE32(UInt32(p.range.lowerBound))
            data.appendLE32(UInt32(p.range.upperBound))
        }
    }

    /// Decode the partition index. Returns (partitions, bytes consumed).
    static func decodePartitions(
        _ data: Data,
        at offset: Int
    ) throws -> ([ModelPartitionEntry], Int) {
        var pos = offset
        guard pos + 4 <= data.count else {
            // An absent block means no runs, which is valid only for an empty
            // array (the tiling check in `parseSidecar` enforces that).
            return ([], 0)
        }
        let count = Int(data.readLE32(at: pos)); pos += 4
        var partitions = [ModelPartitionEntry]()
        partitions.reserveCapacity(count)
        for _ in 0..<count {
            guard pos + 4 <= data.count else {
                throw SynapseKitError.decodingFailure(
                    "ResidentArrayStore.decodePartitions: truncated at model_id length")
            }
            let midLen = Int(data.readLE32(at: pos)); pos += 4
            guard pos + midLen <= data.count else {
                throw SynapseKitError.decodingFailure(
                    "ResidentArrayStore.decodePartitions: truncated in model_id body")
            }
            guard let modelID = String(bytes: data[pos..<(pos + midLen)], encoding: .utf8) else {
                throw SynapseKitError.decodingFailure(
                    "ResidentArrayStore.decodePartitions: invalid UTF-8 model_id")
            }
            pos += midLen
            guard pos + 8 <= data.count else {
                throw SynapseKitError.decodingFailure(
                    "ResidentArrayStore.decodePartitions: truncated at range bounds")
            }
            let lo = Int(data.readLE32(at: pos)); pos += 4
            let hi = Int(data.readLE32(at: pos)); pos += 4
            // `lo..<hi` traps on an inverted range; a corrupt index is an error.
            guard lo <= hi else {
                throw SynapseKitError.decodingFailure(
                    "ResidentArrayStore.decodePartitions: inverted range \(lo)..<\(hi)")
            }
            partitions.append(ModelPartitionEntry(modelID: modelID, range: lo..<hi))
        }
        return (partitions, pos - offset)
    }
}
