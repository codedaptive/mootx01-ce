// dataset_signatures/dataset_signature_sample_size.rs — rows sampled for the
// tier-1 table signature.

/// Maximum number of rows sampled when computing the table-level signature
/// (tier 1). Rows are taken in backend default order — rowid ascending for
/// SQLite. The fixed size keeps the sample window identical on every platform.
pub const DATASET_SIGNATURE_SAMPLE_SIZE: usize = 128;
