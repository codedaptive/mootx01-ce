import Foundation
import MootProductIdentity
import OSLog

private let log = Logger(subsystem: MootProductIdentity.Logging.subsystem, category: "SynapseKit")

extension ResidentArrayStore {
    /// The serving-generation registry the current array was built under (the
    /// header stamp after `load()`, the caller's map after
    /// `rebuild(from:generations:)`).
    public func currentGenerationStamp() -> GenerationStamp {
        generationStamp
    }

    // MARK: - Public API

    /// Load (or reload) the sidecar from disk.
    ///
    /// If the sidecar file is absent, cleanup is attempted and the in-memory
    /// array is left as it is. See `discardStaleTemp` for cleanup rules.
    /// If the file is invalid, the array is left as it is and the generation
    /// stamp is cleared, so `VectorStore` rejects it and rebuilds from the
    /// table. Call this once at startup before vending snapshots.
    public func load() throws {
        guard FileManager.default.fileExists(atPath: sidecarURL.path) else {
            Self.discardStaleTemp(beside: sidecarURL)
            log.info("ResidentArrayStore: no sidecar at \(self.sidecarURL.lastPathComponent); starting empty")
            return
        }
        do {
            let (loaded, stamp) = try ResidentArrayStore.readSidecar(from: sidecarURL)
            self.array = loaded
            storageMayBeMapped = true
            self.generationStamp = stamp
            isDirty = false // in-memory array now matches disk
            log.info("ResidentArrayStore: loaded \(loaded.count) vectors from sidecar")
        } catch {
            log.error("ResidentArrayStore: sidecar load failed (\(error)); starting empty")
            // An invalid sidecar (including one at an earlier format version)
            // does not crash the store. The table is the source of truth;
            // rebuild(from:generations:) will regenerate the sidecar. The
            // array keeps its kind/stride and the store stays open.
            self.generationStamp = [:]
        }
    }

    /// Rebuild the entire sidecar from a [(key, bytes)] list built
    /// under `generations`, the serving-generation registry the records were
    /// fetched with; the stamp rides the header so the next open can tell
    /// this array from one built under another generation.
    ///
    /// Called when the sidecar is absent, corrupted, or out of date with
    /// the SQLite `vectors` table. The slots are laid out grouped by model
    /// (stable: the list's order holds within a model), so callers pass the
    /// list in key order and get each model's slots together in key order.
    ///
    /// - Parameters:
    ///   - records: (key, 32-byte vector bytes) pairs.
    ///   - generations: the registry the records are the serving rows of.
    public func rebuild(
        from records: [(key: VectorRecordKey, bytes: [UInt8])],
        generations: GenerationStamp
    ) throws {
        let newArray = Self.buildArray(from: records, kind: array.kind, stride: array.stride)
        generationStamp = generations
        try persist(newArray)
        storageMayBeMapped = false
        log.info("ResidentArrayStore: rebuilt sidecar with \(records.count) records")
    }

    /// Persist `newArray` to the sidecar under the current generation stamp
    /// and adopt it as the current array.
    ///
    /// The single internal funnel for every on-disk write: it increments
    /// `sidecarWriteCount` (test instrumentation) and clears `isDirty`
    /// because the in-memory array now matches the file. All mutators that
    /// write eagerly route through here so the write count is exact.
    func persist(_ newArray: ResidentVectorArray) throws {
        try Self.writeSidecar(newArray, generations: generationStamp, to: sidecarURL)
        self.array = newArray
        sidecarWriteCount += 1
        isDirty = false
    }

    /// Return a snapshot of the current in-memory array.
    ///
    /// The caller (typically BruteForceIndex or MIHIndex) calls
    /// `build(from:)` on the snapshot to make it the scan target.
    /// The snapshot is value-typed and safe to pass across actor
    /// boundaries.
    public func snapshot() -> ResidentVectorArray {
        array
    }

    /// Rewrite the sidecar dropping all tombstoned slots and grouping the
    /// rest by model.
    ///
    /// The compacted array is ordered by (modelID, key)
    /// (`ResidentVectorArray.compacted()`), one run per model, so the output
    /// is deterministic and reproducible given identical input (arch spec
    /// §4.2: "deterministic output order"). After compaction the tombstone
    /// ratio is 0.
    public func compact() throws {
        let compacted = array.compacted()
        try persist(compacted)
        storageMayBeMapped = false
        log.info("ResidentArrayStore: compacted to \(compacted.count) live vectors")
    }

    // MARK: - Helpers — array construction

    /// Build a ResidentVectorArray from a list of (key, bytes) records,
    /// grouped by model: the records of one model sit together in their input
    /// order, so each model is one run.
    static func buildArray(
        from records: [(key: VectorRecordKey, bytes: [UInt8])],
        kind: VectorKind,
        stride: UInt32
    ) -> ResidentVectorArray {
        let count = UInt32(records.count)
        var storageBytes = [UInt8]()
        storageBytes.reserveCapacity(records.count * Int(stride))
        var keys = [VectorRecordKey]()
        keys.reserveCapacity(records.count)

        for i in modelMajorOrder(records, modelID: { $0.key.modelID }) {
            storageBytes.append(contentsOf: records[i].bytes)
            keys.append(records[i].key)
        }

        // All slots are live (no tombstones in a freshly-built array).
        let tombstones = [UInt64](repeating: 0, count: (records.count + 63) / 64)
        let partitions = ResidentVectorArray.buildPartitions(keys: keys)

        return ResidentVectorArray(
            kind: kind,
            stride: stride,
            count: count,
            storage: Data(storageBytes),
            keys: keys,
            modelPartitions: partitions,
            tombstones: tombstones
        )
    }
}
