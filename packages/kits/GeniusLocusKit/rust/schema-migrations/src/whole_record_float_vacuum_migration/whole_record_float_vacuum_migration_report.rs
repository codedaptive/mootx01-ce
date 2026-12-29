// What the 1.6 -> 1.7 whole-record float vacuum capsule left behind.

use genius_locus_kit::estate_format::EstateFormatVersion;

/// What the capsule left behind.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WholeRecordFloatVacuumMigrationReport {
    /// `vectors` rows of kind 1 deleted by this run.
    pub float_rows: usize,
    /// `hnsw_graph` rows deleted by this run.
    pub graph_rows: usize,
    /// corpus-kit representation claims on vector_index 1 released by this run.
    pub claims_released: usize,
    /// True when the rows were vacuumed (every default-build run); false when
    /// whole-record lane found a whole-record provider named in
    /// the manifest and left an audition estate's rows in place.
    pub vacuumed: bool,
    /// The estate format the capsule stamped.
    pub format: EstateFormatVersion,
}
