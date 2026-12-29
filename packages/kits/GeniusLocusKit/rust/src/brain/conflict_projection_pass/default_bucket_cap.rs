// brain/conflict_projection_pass/default_bucket_cap.rs — the per-bucket
// signature cap.

/// Per-bucket signature cap (M0 §7 `truncated_buckets`). A coordinate
/// with more claims than this keeps its FIRST `bucket_cap` signatures in
/// insertion order and reports the bucket as truncated (F16) — bounded
/// work, visible loss, never a silent sample.
pub const DEFAULT_BUCKET_CAP: usize = 64;
