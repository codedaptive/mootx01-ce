//! Float table scan: the pieces that let `VectorStore` rank a model's float
//! rows page by page, straight from payload bytes, without decoding any row
//! into a vector.
//!
//! The diskBacked float lane (and the fallback after an admission refusal)
//! has no resident index, so every `find_nearest_float` /
//! `find_farthest_float` reads the model's serving-generation rows from the
//! `vectors` table. This module holds the parts of that scan that need no
//! storage:
//!
//! - [`float_scan_page_rows`]: how many rows one page holds, from a byte budget
//!   so peak memory is a page, not the table.
//! - [`plan_page`]: the keyset-paging rule that never splits one item's rows
//!   across two pages.
//! - [`distance_from_bytes`]: the three metrics computed directly from the
//!   little-endian f32 payload bytes (no `Vec<f32>` per candidate).
//! - [`FloatScanTopK`]: the bounded top-k that retains `k` entries and
//!   allocates only to grow, never per candidate.
//! - [`scan_under_stable_serving_generation`]: the retry that keeps a paged
//!   scan from mixing generations when a publish flip lands mid-scan.
//!
//! The order the list returns is the resident float index's (SPEC B-13):
//! distance, then `vec_hash` (FNV-1a 64 of the payload bytes), then
//! `item_id`, then `vector_index`. `model_id` is fixed by the scan and the
//! UNIQUE constraint `(item_id, vector_index, model_id, generation)` makes
//! `(item_id, vector_index)` unique inside one model and generation, so no
//! further key part can decide an order.

mod distance_from_bytes;
mod float_scan_columns;
mod float_scan_generation_attempts;
mod float_scan_max_page_rows;
mod float_scan_min_page_rows;
mod float_scan_page_budget_bytes;
mod float_scan_page_rows;
mod float_scan_row_overhead_bytes;
mod float_scan_top_k;
mod page_end;
mod page_plan;
mod plan_page;
mod scan_under_stable_serving_generation;
#[cfg(test)]
mod tests;

pub use distance_from_bytes::distance_from_bytes;
pub use float_scan_columns::FLOAT_SCAN_COLUMNS;
pub use float_scan_generation_attempts::FLOAT_SCAN_GENERATION_ATTEMPTS;
pub use float_scan_max_page_rows::FLOAT_SCAN_MAX_PAGE_ROWS;
pub use float_scan_min_page_rows::FLOAT_SCAN_MIN_PAGE_ROWS;
pub use float_scan_page_budget_bytes::FLOAT_SCAN_PAGE_BUDGET_BYTES;
pub use float_scan_page_rows::float_scan_page_rows;
pub use float_scan_row_overhead_bytes::FLOAT_SCAN_ROW_OVERHEAD_BYTES;
pub use float_scan_top_k::FloatScanTopK;
pub use page_end::PageEnd;
pub use page_plan::PagePlan;
pub use plan_page::plan_page;
pub use scan_under_stable_serving_generation::scan_under_stable_serving_generation;
