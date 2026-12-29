import Foundation

/// A typed column value for the dataset anomaly scorer.
///
/// The column kind (numeric or categorical) comes from the value itself, not
/// from schema metadata. The scorer classifies a column by its first non-null
/// value and expects every non-null value in that column to share the kind.
public enum DatasetColumnValue: Sendable, Equatable {
    /// A numeric (f64) column value.
    case numeric(Double)
    /// A categorical (string) column value.
    case categorical(String)
    /// A null (missing) column value.
    case null
}
