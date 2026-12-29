// signal_read/signal_read_coverage.rs — SignalReadCoverage, the counts a read receipt reports.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SignalReadCoverage {
    #[serde(skip_serializing_if = "Option::is_none")] pub eligible: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")] pub indexed: Option<usize>,
    pub returned: usize,
    #[serde(skip_serializing_if = "Option::is_none")] pub complete: Option<bool>,
}
