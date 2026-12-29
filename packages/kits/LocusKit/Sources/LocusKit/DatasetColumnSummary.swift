import Foundation
import SubstrateTypes
import SubstrateKernel
import SubstrateLib

/// Schema summary for one column in a dataset handle.
///
/// Stored inside `DatasetHandleContent.columns`. The `dataType` string
/// matches the backend DDL type supplied at `DatasetStore.createDataset`
/// time (e.g. "TEXT", "INTEGER", "REAL"). Case and whitespace are
/// preserved verbatim; no normalisation is applied by the handle layer.
public struct DatasetColumnSummary: Codable, Sendable, Equatable {
    /// Column name. Validated via `validateDatasetColumnIdentifier` at
    /// dataset creation time; this value is already clean when stored here.
    public let name: String

    /// Backend DDL type string (e.g. "TEXT", "INTEGER", "REAL"). Case
    /// and whitespace are preserved verbatim from the schema declaration.
    public let dataType: String

    public init(name: String, dataType: String) {
        self.name = name
        self.dataType = dataType
    }
}
