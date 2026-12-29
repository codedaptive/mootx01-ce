import Foundation

extension BruteForceIndex {
    // MARK: - DenseIndex — build

    /// Replace the current resident array with `newArray`.
    ///
    /// For brute-force, "building" means replacing the array; there is
    /// no secondary index structure. O(1) reference swap.
    public func build(from newArray: ResidentVectorArray) async {
        followed = nil
        array = newArray
        liveSlotsByItem = nil
    }

    /// Serve searches from `cell`, the resident array a `ResidentArrayStore`
    /// owns, instead of from a copy of it.
    ///
    /// The index drops its own array, so between searches the store's buffers
    /// have one holder and its appends grow them in place; each search takes
    /// a value copy of the cell's array for its duration, so it scans one
    /// consistent array while appends proceed (`ResidentArrayCell`). The
    /// content served is the store's current array at every call.
    public func follow(_ cell: ResidentArrayCell) {
        if followed === cell { return }
        followed = cell
        array = ResidentVectorArray.empty(kind: .binary, stride: 32)
        liveSlotsByItem = nil
    }

    /// The array to read right now: the followed cell's, else the index's own.
    func currentArray() -> ResidentVectorArray {
        followed?.read() ?? array
    }

    /// Stop following and take a private copy of the followed array, for the
    /// mutations (`add`, `remove`) that edit the index's own array.
    func detach() {
        guard let cell = followed else { return }
        array = cell.read()
        followed = nil
        liveSlotsByItem = nil
    }

    // MARK: - Snapshot accessor

    /// Return a value-copy of the current resident array.
    ///
    /// Used by VectorStore to rebuild or merge the resident array. Delete
    /// paths resolve keys through `liveKeys(forItemID:)` instead, so a
    /// delete never holds a second reference that forces a copy of the
    /// array on the next mutation. The returned ResidentVectorArray is a value type — safe to read
    /// across actor boundaries after the call resolves.
    public func currentSnapshot() -> ResidentVectorArray {
        currentArray()
    }

    // MARK: - Scan ranges

    /// The slot ranges a search visits: the filtered model's runs, or the
    /// whole array when the filter names no model. A model's slots sit
    /// together, so a model-scoped search touches that model's slots and no
    /// other model's. An absent-model filter returns no range.
    static func scanRanges(in array: ResidentVectorArray, for filter: MetadataFilter?) -> [Range<Int>] {
        if let mid = filter?.modelID {
            return array.modelRuns(for: mid)
        }
        return [0..<Int(array.count)]
    }
}
