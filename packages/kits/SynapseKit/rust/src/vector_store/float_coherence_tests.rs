//! Float-lane state and ordering at the `VectorStore` boundary:
//! - a float batch keeps resident float indexes for both written and untouched models
//! - replacing a float row keeps one live slot per logical position and does
//!   not grow the live float count
//! - the unfiltered table-scan float search orders equal distances by the
//!   engine order (distance, content hash, key), as the resident index does
//! - a non-finite float distance converts to `VectorMatch::distance` by
//!   saturating to the i32 range (NaN to 0)
//!
//! In-crate rather than under `tests/` because the live float count and the
//! content hash are crate-private. Twin: `Tests/SynapseKitTests/FloatLaneCoherenceTests.swift`.

use super::*;
use persistence_kit::{BackendConfiguration, EstateConfiguration, SqliteStorage};

mod support;
mod metric_ordering;
mod float_indexes;
mod tie_breaks;

use support::*;
