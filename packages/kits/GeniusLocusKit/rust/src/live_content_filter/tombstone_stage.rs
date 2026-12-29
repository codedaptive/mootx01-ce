// live_content_filter/tombstone_stage.rs — the degraded-stage name a failed
// CorpusKit tombstone read reports.

/// The degraded stage a failed CorpusKit tombstone read names (GENIUSLOCUSKIT_SPEC
/// "Failure rule"). One constant, so every read that can fail names it the same.
pub(crate) const TOMBSTONE_STAGE: &str = "corpus.tombstones";
