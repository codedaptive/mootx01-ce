// Over 150 lines: one function body (parseSidecar, 173 lines); splitting it would
// change logic.

import Foundation

extension ResidentArrayStore {
    /// Parse the raw .vec bytes into a ResidentVectorArray and the
    /// serving-generation stamp it was built under.
    ///
    /// This is the canonical parser used by both the mmap and heap paths.
    /// It is `internal` so tests can exercise it directly without touching
    /// the filesystem.
    static func parseSidecar(_ data: Data) throws -> (ResidentVectorArray, GenerationStamp) {
        var offset = 0

        // --- Magic ---
        guard data.count >= 4 else {
            throw SynapseKitError.decodingFailure("ResidentArrayStore: sidecar too short for magic")
        }
        let magic = Array(data[0..<4])
        guard magic == kVecMagic else {
            throw SynapseKitError.decodingFailure(
                "ResidentArrayStore: bad magic \(magic); expected VEC1")
        }
        offset = 4

        // --- Version ---
        // readLE16 subscripts data[offset] and data[offset+1] without its own
        // bounds check, so we guard that 2 bytes remain before calling it.
        guard data.count >= offset + 2 else {
            throw SynapseKitError.decodingFailure("ResidentArrayStore: truncated at version field")
        }
        let version = data.readLE16(at: offset)
        offset += 2
        guard version == kVecVersion else {
            throw SynapseKitError.decodingFailure(
                "ResidentArrayStore: unsupported version \(version); expected \(kVecVersion)")
        }

        // --- Kind ---
        guard offset < data.count else {
            throw SynapseKitError.decodingFailure("ResidentArrayStore: truncated at kind")
        }
        let kindRaw = data[offset]; offset += 1
        guard let kind = VectorKind(rawValue: kindRaw) else {
            throw SynapseKitError.decodingFailure(
                "ResidentArrayStore: unknown kind byte \(kindRaw)")
        }

        // --- Stride ---
        // readLE32 subscripts four bytes without its own bounds check.
        guard data.count >= offset + 4 else {
            throw SynapseKitError.decodingFailure("ResidentArrayStore: truncated at stride field")
        }
        let stride = data.readLE32(at: offset); offset += 4

        // --- Count ---
        guard data.count >= offset + 4 else {
            throw SynapseKitError.decodingFailure("ResidentArrayStore: truncated at count field")
        }
        let count = data.readLE32(at: offset); offset += 4

        // --- Live count ---
        // Read and discard: the authoritative live count is recomputed
        // from the tombstone bitmap after load (ResidentVectorArray.liveCount)
        // so a stale header value can never affect search results or stale
        // detection. The field is cross-checked against the bitmap in tests.
        guard data.count >= offset + 4 else {
            throw SynapseKitError.decodingFailure("ResidentArrayStore: truncated at live_count field")
        }
        _ = data.readLE32(at: offset); offset += 4

        // --- Serving-generation stamp ---
        guard data.count >= offset + 4 else {
            throw SynapseKitError.decodingFailure("ResidentArrayStore: truncated at generation_count field")
        }
        let generationCount = Int(data.readLE32(at: offset)); offset += 4
        var generations: GenerationStamp = [:]
        generations.reserveCapacity(generationCount)
        for _ in 0..<generationCount {
            guard data.count >= offset + 4 else {
                throw SynapseKitError.decodingFailure("ResidentArrayStore: truncated at generation model_id length")
            }
            let midLen = Int(data.readLE32(at: offset)); offset += 4
            guard data.count >= offset + midLen else {
                throw SynapseKitError.decodingFailure("ResidentArrayStore: truncated in generation model_id")
            }
            guard let modelID = String(bytes: data[offset..<(offset + midLen)], encoding: .utf8) else {
                throw SynapseKitError.decodingFailure("ResidentArrayStore: generation model_id is not UTF-8")
            }
            offset += midLen
            guard data.count >= offset + 8 else {
                throw SynapseKitError.decodingFailure("ResidentArrayStore: truncated at serving_generation")
            }
            generations[modelID] = Int64(bitPattern: data.readLE64(at: offset)); offset += 8
        }

        // --- Tombstones ---
        guard data.count >= offset + 4 else {
            throw SynapseKitError.decodingFailure("ResidentArrayStore: truncated at tombstone_words field")
        }
        let tombstoneWords = data.readLE32(at: offset); offset += 4
        // Guard against overflow when computing tombstone block byte size:
        // tombstoneWords is UInt32 so the max product is ~34 GB — safe in
        // Int64 but not necessarily in Int on a 32-bit host.  Use a checked
        // multiply so a malformed sidecar can't cause overflow.
        let tombstoneBlockBytes: Int
        let (tsBytes, tsOverflow) = Int(tombstoneWords).multipliedReportingOverflow(by: 8)
        guard !tsOverflow else {
            throw SynapseKitError.decodingFailure("ResidentArrayStore: tombstone block size overflows")
        }
        tombstoneBlockBytes = tsBytes
        guard offset + tombstoneBlockBytes <= data.count else {
            throw SynapseKitError.decodingFailure("ResidentArrayStore: truncated in tombstone block")
        }
        var tombstones = [UInt64]()
        tombstones.reserveCapacity(Int(tombstoneWords))
        for _ in 0..<Int(tombstoneWords) {
            // Each 8-byte readLE64 is safe: the tombstoneBlockBytes guard above
            // ensures the entire tombstone block is within data.
            let word = data.readLE64(at: offset); offset += 8
            tombstones.append(word)
        }

        // --- Vectors block ---
        // Guard against overflow in count * stride before checking bounds.
        // Both count and stride are UInt32; their product as Int can overflow
        // on 32-bit platforms or with pathological values.
        let vectorsBytes: Int
        let (vb, vbOverflow) = Int(count).multipliedReportingOverflow(by: Int(stride))
        guard !vbOverflow else {
            throw SynapseKitError.decodingFailure("ResidentArrayStore: vectors block size overflows")
        }
        vectorsBytes = vb
        guard offset + vectorsBytes <= data.count else {
            throw SynapseKitError.decodingFailure("ResidentArrayStore: truncated in vectors block")
        }
        // The Data slice shares the sidecar's buffer. When the sidecar was loaded
        // via .mappedIfSafe this stays mmap-backed, so the OS page cache manages
        // residency instead of a heap copy.
        let vectorData = data[offset..<(offset + vectorsBytes)]
        offset += vectorsBytes

        // --- Keys block ---
        // String interning: modelID and modelVersion repeat for every key in a
        // partition, so one shared String instance per unique value is kept.
        // Swift String is CoW, so the interned reference is not copied; all keys
        // hold one pointer to the same storage.
        var stringIntern: [String: String] = [:]
        func intern(_ s: String) -> String {
            if let existing = stringIntern[s] { return existing }
            stringIntern[s] = s
            return s
        }
        var keys = [VectorRecordKey]()
        keys.reserveCapacity(Int(count))
        for _ in 0..<Int(count) {
            let (key, bytesRead) = try decodeKey(data, at: offset, intern: intern)
            keys.append(key)
            offset += bytesRead
        }

        // --- Partition index ---
        // The run table is derivable from the keys, and a scan trusts it to
        // name each model's slots: a table that is not the keys' own is a
        // corrupt or foreign sidecar, rejected like a bad magic so the store
        // rebuilds from the table rather than scanning the wrong slots.
        let (partitions, partBytesRead) = try decodePartitions(data, at: offset)
        offset += partBytesRead
        _ = offset // silence unused-variable warning
        guard partitions == ResidentVectorArray.buildPartitions(keys: keys) else {
            throw SynapseKitError.decodingFailure(
                "ResidentArrayStore: partition index is not the model run table of the keys")
        }

        return (ResidentVectorArray(
            kind: kind,
            stride: stride,
            count: count,
            storage: vectorData,
            keys: keys,
            modelPartitions: partitions,
            tombstones: tombstones
        ), generations)
    }
}
