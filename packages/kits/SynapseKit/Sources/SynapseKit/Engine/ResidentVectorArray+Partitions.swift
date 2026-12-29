import Foundation

extension ResidentVectorArray {
    // MARK: - Partition lookup

    /// The slot ranges of `modelID`: its runs, in slot order. Empty when the
    /// model has no slot. Every slot in a returned range holds `modelID`
    /// (live or tombstoned), so a model-scoped scan walks only these ranges.
    public func modelRuns(for modelID: String) -> [Range<Int>] {
        modelPartitions.filter { $0.modelID == modelID }.map(\.range)
    }

    /// Slots a scan scoped to `modelID` visits, tombstoned ones included: the
    /// total length of the model's runs. With each model's slots laid out
    /// together this is the model's own slot count, and the sum over all
    /// models is `count`.
    public func modelScanSlotCount(for modelID: String) -> Int {
        var total = 0
        for run in modelPartitions where run.modelID == modelID { total += run.range.count }
        return total
    }

    /// True when the run table has grown past what a scan should walk to find
    /// one model's slots: more runs than `kModelRunFloor` and more than one per
    /// `kModelRunSlotsPerRun` slots. A fresh or compacted array has one run per
    /// model; interleaved single-record appends add runs. The owner answers a
    /// true result by compacting (`compacted()`).
    public var isFragmented: Bool {
        let runs = modelPartitions.count
        return runs > kModelRunFloor && runs > Int(count) / kModelRunSlotsPerRun
    }

    /// The run table of `keys`: one run per maximal stretch of consecutive
    /// slots that share a model. The reference every incremental update
    /// (`extendPartitions`) must equal.
    public static func buildPartitions(keys: [VectorRecordKey]) -> [ModelPartitionEntry] {
        var runs: [ModelPartitionEntry] = []
        extendPartitions(&runs, keys: keys, from: 0)
        return runs
    }

    /// Bring `runs`, the run table of `keys[..<start]`, up to date for all of
    /// `keys`: the slots `start...` were appended. A slot of the model that ends
    /// the table extends that run; any other model opens a new run. Costs the
    /// appended slots, not the array.
    public static func extendPartitions(
        _ runs: inout [ModelPartitionEntry],
        keys: [VectorRecordKey],
        from start: Int
    ) {
        guard start < keys.count else { return }
        for idx in start..<keys.count {
            let modelID = keys[idx].modelID
            if let last = runs.last, last.modelID == modelID {
                runs[runs.count - 1] = ModelPartitionEntry(
                    modelID: modelID, range: last.range.lowerBound..<(idx + 1))
            } else {
                runs.append(ModelPartitionEntry(modelID: modelID, range: idx..<(idx + 1)))
            }
        }
    }
}
