//! Typed reads of a decoded recall-lens request's values.
use genius_locus_kit::signal_read::SignalSelector;

use super::{V2RecallLensRequest, V2RecallLensValue};

impl V2RecallLensRequest {
    /// Explicit selected-signal mode; absence takes the preset route.
    pub fn selected_signal(&self) -> Option<&SignalSelector> {
        match self.values.get("signal") {
            Some(V2RecallLensValue::Signal(signal)) => Some(signal),
            _ => None,
        }
    }

    pub(super) fn optional_string(&self, key: &str) -> Option<&str> {
        match self.values.get(key) {
            Some(V2RecallLensValue::String(value)) => Some(value),
            _ => None,
        }
    }
}
