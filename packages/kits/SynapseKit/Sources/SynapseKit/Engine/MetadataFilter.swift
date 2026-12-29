import Foundation

// MARK: - MetadataFilter

/// An optional pre-filter applied before distance ranking.
///
/// A value that carries a modelID constraint, the most common filter at
/// the engine level. Extending it requires a spec update.
///
/// Nil means "no filter — scan all records for this index."
///
/// Thread-safety: value type, Sendable.
public struct MetadataFilter: Sendable, Equatable {
    /// If set, restrict the scan to records whose modelID equals this
    /// value. Matches VectorRecordKey.modelID exactly.
    public let modelID: String?

    /// If set, restrict the scan to records whose modelVersion equals
    /// this value. Both modelID and modelVersion must match when both
    /// are non-nil. Cross-version comparisons are forbidden per spec I-4.
    public let modelVersion: String?

    public init(modelID: String? = nil, modelVersion: String? = nil) {
        self.modelID = modelID
        self.modelVersion = modelVersion
    }

    /// Convenience: filter to a single (modelID, modelVersion) pair.
    public static func exact(modelID: String, modelVersion: String) -> MetadataFilter {
        MetadataFilter(modelID: modelID, modelVersion: modelVersion)
    }

    /// Apply this filter to a VectorRecordKey. Returns true if the
    /// key passes (i.e. should be included in the scan).
    ///
    /// Nil fields are wildcards: a nil modelID matches any modelID.
    public func accepts(_ key: VectorRecordKey) -> Bool {
        if let required = modelID, key.modelID != required { return false }
        if let required = modelVersion, key.modelVersion != required { return false }
        return true
    }
}
