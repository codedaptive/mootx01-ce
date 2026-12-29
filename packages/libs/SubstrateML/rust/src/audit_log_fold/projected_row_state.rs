// audit_log_fold/projected_row_state.rs
//
// `ProjectedRowState`: Projected row state — the result of folding a row's audit events.

use substrate_types::{LatticeAnchor, NounType, RowId};
use substrate_types::hlc::HLC;

/// Projected row state — the result of folding a row's audit
/// events.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProjectedRowState {
    pub row_id: RowId,
    pub noun_type: NounType,
    pub state_raw: u8,
    pub adjective_bitmap: i64,
    pub operational_bitmap: i64,
    pub provenance_bitmap: i64,
    pub lattice_anchor: LatticeAnchor,
    pub tombstoned: bool,
    pub last_event_hlc: HLC,
}
