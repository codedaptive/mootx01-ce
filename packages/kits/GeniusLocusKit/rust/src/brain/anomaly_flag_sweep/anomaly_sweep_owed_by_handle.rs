// brain/anomaly_flag_sweep/anomaly_sweep_owed_by_handle.rs — the retained
// owed sets per open estate.

use std::collections::HashMap;

use super::AnomalySweepOwed;
use crate::handle::EstateHandle;

/// The retained owed sets per open estate, on the coordinator. Dropped in
/// `close`.
pub type AnomalySweepOwedByHandle = std::cell::RefCell<HashMap<EstateHandle, AnomalySweepOwed>>;
