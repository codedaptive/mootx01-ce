//! dataset_signatures.rs: layered dataset signatures.
//!
//! ## Architecture
//!
//! Two tiers of content fingerprint are computed and stored in the dataset
//! handle's `DatasetHandleContent` JSON payload:
//!
//!   **Tier 1 (table):** One SHA-256 over the dataset schema (column names and
//!   declared types, sorted ascending) concatenated with up to
//!   `DATASET_SIGNATURE_SAMPLE_SIZE` (128) sampled rows in backend default
//!   order. Domain tag `0x10` distinguishes this preimage from Merkle
//!   node/leaf preimages (`0x00`–`0x03`). Stored in
//!   `DatasetHandleContent::table_signature`.
//!
//!   **Tier 2 (column):** One SHA-256 per column over (name, declared type,
//!   value-distribution sketch). The sketch: distinct count, null count, min,
//!   max from `ColumnStats`, plus top-`DATASET_SIGNATURE_TOP_K` (20)
//!   most-frequent values derived from `sampled_rows`. Domain tag `0x11`.
//!   Stored in `DatasetHandleContent::column_signatures` keyed by column name.
//!
//! ## Why SHA-256 / reuse rationale
//!
//! `substrate_kernel::sha256::hash` is the primitive for content-addressing
//! audit log entries (cookbook §5.1). Its FIPS 180-4 output is fixed for a
//! given input, so the signature is stable across platforms. Domain tags
//! (`0x10`/`0x11`) isolate these preimages from the Merkle scheme's
//! (`0x00`–`0x03`) without requiring a separate primitive.
//!
//! ## No row fingerprints
//!
//! Individual row fingerprints are out of scope. This module operates on
//! pre-fetched `sampled_rows` passed by the tool layer, keeping query overhead
//! under caller control.
//!
//! ## Call contract
//!
//! ```text
//! // Fetch the sample (at most DATASET_SIGNATURE_SAMPLE_SIZE rows).
//! let sampled_rows = dataset_store.query_rows(
//!     dataset_id, None, &[], Some(DATASET_SIGNATURE_SAMPLE_SIZE), None, None
//! )?;
//! let stats_by_col = columns.iter()
//!     .map(|c| Ok((c.name.clone(), dataset_store.column_stats(dataset_id, &c.name)?)))
//!     .collect::<Result<_, _>>()?;
//! // now_ms: the caller's instant, epoch milliseconds.
//! let updated_drawer = compute_dataset_signatures(
//!     &estate, &drawer_id, &columns, &stats_by_col, &sampled_rows, now_ms
//! )?;
//! ```

mod byte_helpers;
mod canonical_value_bytes;
mod column_signature_preimage;
mod compute_dataset_signatures;
mod compute_top_k;
mod dataset_signature_sample_size;
mod dataset_signature_top_k;
mod table_signature_preimage;

#[cfg(test)]
mod dataset_signatures_tests;

pub use canonical_value_bytes::canonical_value_bytes;
pub use column_signature_preimage::column_signature_preimage;
pub use compute_dataset_signatures::compute_dataset_signatures;
pub use compute_top_k::compute_top_k;
pub use dataset_signature_sample_size::DATASET_SIGNATURE_SAMPLE_SIZE;
pub use dataset_signature_top_k::DATASET_SIGNATURE_TOP_K;
pub use table_signature_preimage::table_signature_preimage;
