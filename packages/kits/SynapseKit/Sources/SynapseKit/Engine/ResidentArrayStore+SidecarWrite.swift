import Foundation
import Synchronization
#if canImport(Darwin)
import Darwin
#elseif canImport(Glibc)
import Glibc
#endif

extension ResidentArrayStore {
    // MARK: - Sidecar I/O

    /// Write a ResidentVectorArray built under `generations` to the .vec
    /// sidecar format.
    ///
    /// Format (all integers little-endian):
    ///   magic(4) | version(2) | kind(1) | stride(4) | count(4)
    ///   | live_count(4) | generation_count(4)
    ///   | generations(4B len | model_id | 8B serving_generation, ascending model_id)
    ///   | tombstone_words(4) | tombstones(8×T)
    ///   | vectors(count×stride)
    ///   | keys(variable, see encodeKey)
    ///   | partition_index(variable, see encodePartitions)
    ///
    /// The format is byte-identical across Apple and Linux/Windows
    /// for the same logical array (arch spec §4.3).
    static func writeSidecar(
        _ arr: ResidentVectorArray, generations: GenerationStamp, to url: URL
    ) throws {
        var data = Data()
        data.reserveCapacity(128 + arr.storage.count)

        // Magic + version + kind + stride + count + live_count
        data.append(contentsOf: kVecMagic)
        data.appendLE16(kVecVersion)
        data.append(arr.kind.rawValue)
        data.appendLE32(arr.stride)
        data.appendLE32(arr.count)
        // live_count: non-tombstoned slot count. Written for format
        // completeness; the reader discards it and VectorStore stale detection
        // counts live slots from the tombstone bitmap instead.
        data.appendLE32(arr.liveCount)
        // Serving-generation stamp, ascending model_id: a sorted walk keeps the
        // bytes deterministic for the same registry.
        data.appendLE32(UInt32(generations.count))
        for modelID in generations.keys.sorted() {
            let midBytes = Array(modelID.utf8)
            data.appendLE32(UInt32(midBytes.count))
            data.append(contentsOf: midBytes)
            data.appendLE64(UInt64(bitPattern: generations[modelID]!))
        }

        // Tombstone block
        let tombstoneWords = UInt32(arr.tombstones.count)
        data.appendLE32(tombstoneWords)
        for word in arr.tombstones {
            data.appendLE64(word)
        }

        // Vectors block (packed, fixed-stride)
        data.append(contentsOf: arr.storage)

        // Keys block
        for key in arr.keys {
            encodeKey(key, into: &data)
        }

        // Model partition index
        encodePartitions(arr.modelPartitions, into: &data)

        // Write to a unique temp then rename(2) over the sidecar, so readers
        // see a whole file even when other stores or processes write this path.
        // Write plainly: Foundation's atomic option would add another temp.
        // On failure, attempt to remove this temp. Reads and missing-sidecar
        // loads attempt cleanup of recognised other-PID temps when the probe fails.
        let tmp = sidecarTempURL(url)
        do {
            try data.write(to: tmp, options: [])
            guard rename(tmp.path, url.path) == 0 else {
                throw SynapseKitError.storeUnavailable(
                    "ResidentArrayStore.writeSidecar: rename failed: \(String(cString: strerror(errno)))")
            }
        } catch {
            try? FileManager.default.removeItem(at: tmp)
            throw error
        }
    }
}
