//! substrate-types: Layer 1 of the four-package substrate (cookbook v1.0 §20, I-30).
//!
//! Primarily data types; also exports canonical reference compute
//! modules (hamming, simhash, fnv, or_reduce, bitwise) and
//! HLCGenerator, which are logically inseparable from the types
//! they extend.

pub mod as_of_coordinate;
pub mod audit_event;
pub mod bit_tensor;
pub mod bitwise;
pub mod block_mask;
pub mod content_hash;
pub mod count_vector;
pub mod epoch_millis;
pub mod fingerprint256;
pub mod float_simhash_planes;
pub mod fnv;
pub mod gset;
pub mod hamming;
pub mod jaccard;
pub mod json_whole_number;
pub mod hlc;
pub mod hyperplane;
pub mod lattice_anchor;
pub mod matrix_c;
pub mod matrix_f;
pub mod matrix_o;
pub mod matrix_t;
pub mod matrix_wire_error;
pub mod merkle_domain;
pub mod merkle_root;
pub mod noun_type;
pub mod or_reduce;
pub mod recall_types;
pub mod row;
pub mod row_bitmaps;
pub mod row_state;
pub mod simhash;
pub mod snapshot_id;
pub mod time_range;

/// Re-export the primary types at the crate root for ergonomic
/// `use substrate_types::{...};` access.
pub use as_of_coordinate::AsOfCoordinate;
pub use audit_event::AuditEvent;
pub use block_mask::BlockMask;
pub use content_hash::ContentHash;
pub use fingerprint256::Fingerprint256;
pub use float_simhash_planes::FloatSimHashPlanes;
pub use hlc::HLC;
pub use json_whole_number::{decode_json_whole_number, JsonWholeNumberError};
pub use lattice_anchor::LatticeAnchor;
pub use matrix_c::MatrixC;
pub use matrix_f::MatrixF;
pub use matrix_o::MatrixO;
pub use matrix_t::MatrixT;
pub use matrix_wire_error::MatrixWireError;
pub use merkle_domain::MerkleDomain;
pub use merkle_root::MerkleRoot;
pub use noun_type::NounType;
pub use recall_types::{DistanceBreakdown, RecallResult, RecallScore, RowProjection};
pub use row::{Row, RowId};
pub use row_bitmaps::{BitVector216, RowBitmaps};
pub use row_state::{RowState, RowStateCluster, RowStateError, RowVerb};
pub use snapshot_id::SnapshotId;
pub use time_range::TimeRange;

/// Crate version string, matching `version` in Cargo.toml.
pub const VERSION: &str = "1.0.0-skeleton";

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn skeleton_version() {
        assert_eq!(VERSION, "1.0.0-skeleton");
    }
}
