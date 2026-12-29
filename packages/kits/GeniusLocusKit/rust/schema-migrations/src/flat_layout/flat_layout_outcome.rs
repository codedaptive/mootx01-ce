use std::path::PathBuf;

/// What one `FlatLayoutMigration::run` did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FlatLayoutOutcome {
    /// No flat estate is pending for the record. Nothing was touched.
    NothingToMove,
    /// The named files moved into the record's directory, in this order. The
    /// install key is not listed.
    Moved { files: Vec<String> },
    /// Both the flat and the catalog database exist. Nothing was touched.
    Refused { flat: PathBuf, catalog: PathBuf },
    /// A key for another estate is held for `destination`, the record's
    /// database path. Nothing was touched.
    RefusedKeyConflict { destination: PathBuf },
}
