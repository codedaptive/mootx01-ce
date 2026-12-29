//! DenseIndex — seam protocol for dense vector indexes.
//!
//! Concrete implementations (brute-force, MIH, native ANN) plug in here.
//! The protocol is the single seam point, so an index can be swapped without
//! touching search callers.
//!
//! `IndexKind` is an advisory tag; callers may use it to choose between
//! index implementations at startup.

use crate::engine::hit::DenseHit;
use crate::engine::key::VectorRecordKey;
use crate::engine::metric::DenseMetric;
use crate::engine::payload::VectorPayload;
use crate::error::SynapseKitError;

mod dense_index;
mod index_kind;
mod metadata_filter;
mod search_direction;
#[cfg(test)]
mod tests;

pub use dense_index::DenseIndex;
pub use index_kind::IndexKind;
pub use metadata_filter::MetadataFilter;
pub use search_direction::SearchDirection;
