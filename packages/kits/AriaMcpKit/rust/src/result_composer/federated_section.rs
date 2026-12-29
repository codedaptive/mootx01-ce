//! `FederatedSection`, one per-estate section of federated recall.

use super::{CandidateRowData, ControlSignals};

/// One per-estate section for federated recall (§11.2).
pub struct FederatedSection {
    pub estate_name: String,
    pub estate_id: String,
    pub rows: Vec<CandidateRowData>,
    pub control: ControlSignals,
}
