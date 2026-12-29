//! FloatBruteForceIndex: float32 brute-force dense index.
//!
//! Exact brute-force linear scan for VectorKind::Float32 vectors.
//! Implements the DenseIndex trait for float32 payloads over a
//! ResidentVectorArray.
//!
//! # Determinism boundary (arch spec §6)
//!
//! THIS LANE IS NOT FOUR-WAY BIT-IDENTICAL.
//!
//! Float arithmetic (cosine, L2, dot) is reproducible within one
//! build/config/platform but is NOT guaranteed bit-identical across
//! Swift and Rust or across different hardware. This is a DOCUMENTED
//! PROPERTY of IEEE-754 float arithmetic and of the float lane, not
//! a bug or an I-7 violation. Tests assert within-config reproducibility
//! and recall correctness; they do NOT assert four-way bit-identity.
//!
//! Float rounding prevents a four-way bit-identity guarantee; the binary lane
//! (BruteForceIndex) provides the four-way oracle instead.
//!
//! # Shared engine types
//!
//! This file does NOT modify any shared engine type. If a new field is
//! needed on a shared type, that is a change to the shared types with a
//! spec update, not a local addition.

use crate::engine::hit::DenseHit;
use crate::engine::key::VectorRecordKey;
use crate::engine::metric::{DenseMetric, FloatMetric};
use crate::engine::payload::{VectorKind, VectorPayload};
use crate::engine::resident::ResidentVectorArray;
use crate::engine::seam::{DenseIndex, IndexKind, MetadataFilter, SearchDirection};
use crate::error::SynapseKitError;

// MARK: - FloatBruteForceIndex

/// Brute-force exact linear scan for the float32 dense lane.
///
/// Implements `DenseIndex` for `VectorKind::Float32` payloads. Every
/// search performs a complete O(n) scan of the resident array. This is
/// correct and required — it is the float lane's conformance oracle.
///
/// Metrics: `Float(FloatMetric::Cosine)`, `Float(FloatMetric::L2)`,
/// `Float(FloatMetric::Dot)`. Passing a binary metric throws
/// `SynapseKitError::InvalidPayload`.
///
/// Float determinism: reproducible within one build/config. NOT
/// four-way bit-identical across Swift and Rust. See module docstring.
pub struct FloatBruteForceIndex {
    /// The packed resident array backing all searches. None before
    /// the first build() call; search on None returns empty.
    array: Option<ResidentVectorArray>,
}

mod dense_index_impl;
mod float_brute_force_index_default;
mod float_distance;
mod new;
mod positions;
mod search_directed;
mod search_farthest;
#[cfg(test)]
mod tests;

pub use float_distance::float_distance;
