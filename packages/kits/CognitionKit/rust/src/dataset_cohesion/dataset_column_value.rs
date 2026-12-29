//! The typed column value the anomaly scorer reads.

/// A typed column value for the dataset anomaly scorer.
///
/// The column kind (numeric vs categorical) is determined from the value itself.
/// All non-null values in a column are expected to be the same kind (well-formed
/// dataset); the scorer uses the first non-null value to classify the column.
#[derive(Debug, Clone, PartialEq)]
pub enum DatasetColumnValue {
    /// A numeric (f64) column value.
    Numeric(f64),
    /// A categorical (String) column value.
    Categorical(String),
    /// A null (missing) column value.
    Null,
}
