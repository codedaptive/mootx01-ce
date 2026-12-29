//! Test setup for precedence_recipe: the fixtures and helpers its tests share.

use substrate_ml::temporal_causality_fold::{TemporalAuditEntry, TemporalFieldCoord};
use substrate_types::hlc::HLC;

pub(super) fn coord(field: &str, value: &str) -> TemporalFieldCoord {
    TemporalFieldCoord::new(field, value)
}

pub(super) fn entry(hlc: HLC, coords: Vec<TemporalFieldCoord>) -> TemporalAuditEntry {
    TemporalAuditEntry::new(hlc, coords)
}
