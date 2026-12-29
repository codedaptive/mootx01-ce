// temporal_compression/temporal_window.rs
//
// `TemporalWindow`.

use substrate_types::fingerprint256::Fingerprint256;
use substrate_types::hlc::HLC;

use super::WindowLevel;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TemporalWindow {
    pub start_hlc: HLC,
    pub end_hlc: HLC,
    pub level: WindowLevel,
    pub fingerprint: Fingerprint256,
    pub row_count: u32,
}
