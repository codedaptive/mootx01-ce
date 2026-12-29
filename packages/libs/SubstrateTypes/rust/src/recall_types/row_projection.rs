use crate::fingerprint256::Fingerprint256;
use crate::hlc::HLC;
use crate::lattice_anchor::LatticeAnchor;
use crate::row::RowId;

/// Minimal projection of a substrate row consumed by recall
/// primitives.
///
/// Deliberately omits the verbatim content blob (rung 1) and
/// structured metadata (rung 2 beyond bitmaps). Primitives operate
/// on the structural fingerprint and bitmap predicates; verbatim
/// content is fetched separately after ranking is settled.
#[derive(Debug, Clone)]
pub struct RowProjection {
    /// Row identifier.
    pub row_id: RowId,
    /// Capture-time HLC.
    pub capture_hlc: HLC,
    /// Structural fingerprint used by the recall primitives.
    pub fingerprint: Fingerprint256,
    /// Lattice anchor (UDC code and Q-ID pointer).
    pub lattice: LatticeAnchor,
    /// Three bitmap columns as raw u64 (adjective, operational,
    /// provenance).
    pub bitmaps: (u64, u64, u64),
    /// Raw row state discriminant (RowState::Active = 0, etc.), kept as
    /// u8 so this type does not import RowState.
    pub row_state: u8,
}
