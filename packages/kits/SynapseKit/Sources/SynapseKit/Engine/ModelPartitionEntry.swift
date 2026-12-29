import Foundation

// MARK: - Model partition

/// One run of the model partition index: a modelID and a range of
/// consecutive slots that all hold that model.
///
/// The runs of an array tile its slots in slot order: the first run starts at
/// slot 0, each run starts where the previous one ends, the last ends at
/// `count`, and two neighbouring runs never share a model (they would be one
/// run). A model's slots are the union of its runs. An array built or compacted
/// from a record list has one run per model; each append adds at most one run
/// per model, and the store compacts when the run count says the layout has
/// scattered (`ResidentVectorArray.isFragmented`). Tombstoned slots stay
/// inside their run and are skipped by the scan.
public struct ModelPartitionEntry: Sendable, Equatable {
    /// The model this partition covers.
    public let modelID: String
    /// Model weights version for this partition. Runs are keyed by modelID
    /// only and the builders leave this empty (""), so it does not describe
    /// the versions of the slots in the run.
    public let modelVersion: String
    /// Half-open index range [start, end) into the keys and storage arrays;
    /// every slot in it holds `modelID`, live or tombstoned.
    public let range: Range<Int>

    public init(modelID: String, modelVersion: String = "", range: Range<Int>) {
        self.modelID = modelID
        self.modelVersion = modelVersion
        self.range = range
    }
}
