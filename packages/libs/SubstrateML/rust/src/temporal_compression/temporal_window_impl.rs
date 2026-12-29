// temporal_compression/temporal_window_impl.rs
//
// Inherent impl of `TemporalWindow`.

use substrate_types::fingerprint256::Fingerprint256;
use substrate_types::hlc::HLC;

use super::{TemporalWindow, WindowLevel};

impl TemporalWindow {
    pub fn empty(level: WindowLevel) -> Self {
        Self {
            start_hlc: HLC::zero(),
            end_hlc: HLC::zero(),
            level,
            fingerprint: Fingerprint256::ZERO,
            row_count: 0,
        }
    }
}
