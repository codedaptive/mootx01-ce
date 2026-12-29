//! Substrate row data structures per cookbook §2.1.
//!
//! Pure data; the verbs that mutate rows live in substrate-lib.

use crate::fingerprint256::Fingerprint256;
use crate::lattice_anchor::LatticeAnchor;
use crate::noun_type::NounType;
use crate::row_state::RowState;

/// Row identifier: a 128-bit value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct RowId(pub u128);

/// One substrate row: identity, noun and state, the three bitmap columns,
/// structural fingerprint, lattice anchor, and optional lineage and content.
#[derive(Debug, Clone)]
pub struct Row {
    /// Row identifier.
    pub id: RowId,
    /// Noun category.
    pub noun_type: NounType,
    /// Lifecycle state.
    pub state: RowState,
    /// Adjective bitmap column.
    pub adjective_bitmap: i64,
    /// Operational bitmap column.
    pub operational_bitmap: i64,
    /// Provenance bitmap column.
    pub provenance_bitmap: i64,
    /// 256-bit structural fingerprint.
    pub fingerprint: Fingerprint256,
    /// UDC and Q-ID anchor.
    pub lattice_anchor: LatticeAnchor,
    /// Lineage parent, if any.
    pub lineage_id: Option<RowId>,
    /// Verbatim content blob, if held. Recall projections omit it.
    pub content: Option<Vec<u8>>,
}
