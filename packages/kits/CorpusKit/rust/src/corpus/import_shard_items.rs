// import_shard_items.rs: `Corpus::IMPORT_SHARD_ITEMS`, the import work-slice size.

use super::*;

impl Corpus {
    /// Items per import work slice. Fixed (not n/cores) so a 10k pass yields
    /// more slices than workers — better load balancing, same rationale as
    /// REEMBED_BATCH_SIZE. Slice COUNT scales with import size; worker/thread
    /// count does NOT — it is capped at available_parallelism() in
    /// `ingest_batch_import_sharded` (each worker owns ONE shard file and pulls
    /// slices from a shared counter).
    pub(super) const IMPORT_SHARD_ITEMS: usize = 2500;
}
