// brain/duty_census/duty_census_by_handle.rs — the per-estate census state
// the coordinator holds.

use std::collections::HashMap;

use super::DutyCensus;
use crate::EstateHandle;

/// Per-estate census state held by the coordinator.
pub type DutyCensusByHandle = std::cell::RefCell<HashMap<EstateHandle, DutyCensus>>;
